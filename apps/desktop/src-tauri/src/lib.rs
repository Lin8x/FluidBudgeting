//! FluidBudgeting native shell (Windows, macOS, Linux, Android).
//!
//! The whole app (UI + Rust core compiled to WebAssembly) runs in the system webview.
//! This crate only adds what a browser can't do: private file storage, network calls
//! without CORS limits, and signed in-app updates. There is no background service,
//! no tray icon, and closing the window quits the app.

mod update;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Files the webview may read and write in the app's private data folder.
const FILES: &[&str] = &["vault.fbv", "guard.json"];

fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

#[tauri::command]
fn load_file(app: AppHandle, name: String) -> Result<Option<Vec<u8>>, String> {
    if !FILES.contains(&name.as_str()) {
        return Err("not allowed".into());
    }
    let p = data_dir(&app)?.join(&name);
    match std::fs::read(&p) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Atomic write (temp file + rename), so a crash mid-save never corrupts the vault.
#[tauri::command]
fn save_file(app: AppHandle, name: String, data: Option<Vec<u8>>) -> Result<(), String> {
    if !FILES.contains(&name.as_str()) {
        return Err("not allowed".into());
    }
    let dir = data_dir(&app)?;
    let p = dir.join(&name);
    match data {
        None => match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        },
        Some(b) => {
            let tmp = dir.join(format!(".{name}.tmp"));
            {
                use std::io::Write;
                let mut f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
                f.write_all(&b).map_err(|e| e.to_string())?;
                f.sync_all().map_err(|e| e.to_string())?;
            }
            std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
        }
    }
}

#[derive(Deserialize)]
struct HttpReq {
    url: String,
    method: Option<String>,
    headers: Option<std::collections::HashMap<String, String>>,
    body: Option<String>,
}

#[derive(Serialize)]
struct HttpRes {
    status: u16,
    body: String,
}

pub(crate) fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("FluidBudgeting/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .timeout(Duration::from_secs(60))
        .build()
        .expect("http client")
}

/// HTTPS requests for bank sync (SimpleFIN) and price quotes. Credentials stay in
/// headers and are never logged.
#[tauri::command]
async fn http_request(req: HttpReq) -> Result<HttpRes, String> {
    if !req.url.starts_with("https://") {
        return Err("Only https:// is allowed".into());
    }
    let method = reqwest::Method::from_bytes(req.method.as_deref().unwrap_or("GET").as_bytes()).map_err(|e| e.to_string())?;
    let mut r = client().request(method, &req.url);
    for (k, v) in req.headers.unwrap_or_default() {
        r = r.header(k, v);
    }
    if let Some(b) = req.body {
        r = r.body(b);
    }
    let res = r.send().await.map_err(|e| format!("Network error: {}", e.without_url()))?;
    Ok(HttpRes { status: res.status().as_u16(), body: res.text().await.map_err(|e| e.to_string())? })
}

/// Open an https link in the user's browser.
///
/// On Linux, `xdg-open` often fails from inside an AppImage (its bundled libraries leak into
/// the child through LD_LIBRARY_PATH and friends) or on desktops without a configured default
/// browser. So we try `xdg-open` with a clean environment, then the other common launchers and
/// browsers. The web side copies the link to the clipboard if every one of them fails.
// async: runs off the main thread, since trying launchers can take a few seconds.
#[tauri::command(async)]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://") || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Only https:// links can be opened".into());
    }
    #[cfg(all(target_os = "linux", not(target_os = "android")))]
    {
        let _ = &app;
        linux_open::open(&url)
    }
    #[cfg(not(all(target_os = "linux", not(target_os = "android"))))]
    {
        use tauri_plugin_opener::OpenerExt;
        app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
    }
}

#[cfg(all(target_os = "linux", not(target_os = "android")))]
mod linux_open {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    /// Variables an AppImage (or a Flatpak/Snap wrapper) sets that break system programs.
    const STRIP: &[&str] = &[
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "GDK_PIXBUF_MODULE_FILE",
        "GDK_PIXBUF_MODULEDIR",
        "GIO_MODULE_DIR",
        "GIO_EXTRA_MODULES",
        "GTK_PATH",
        "GTK_EXE_PREFIX",
        "GTK_DATA_PREFIX",
        "GTK_IM_MODULE_FILE",
        "GSETTINGS_SCHEMA_DIR",
        "PYTHONHOME",
        "PYTHONPATH",
        "PERLLIB",
        "QT_PLUGIN_PATH",
        "GST_PLUGIN_SYSTEM_PATH",
        "GST_PLUGIN_SYSTEM_PATH_1_0",
        "GST_PLUGIN_SCANNER",
        "WEBKIT_EXEC_PATH",
    ];

    fn clean(cmd: &mut Command) {
        for k in STRIP {
            cmd.env_remove(k);
        }
        // Keep the user's own data dirs but drop the ones inside the AppImage mount.
        if let Ok(appdir) = std::env::var("APPDIR") {
            for k in ["XDG_DATA_DIRS", "PATH"] {
                if let Ok(v) = std::env::var(k) {
                    let kept: Vec<&str> = v.split(':').filter(|p| !p.is_empty() && !p.starts_with(&appdir)).collect();
                    let fallback = if k == "PATH" { "/usr/local/bin:/usr/bin:/bin" } else { "/usr/local/share:/usr/share" };
                    cmd.env(k, if kept.is_empty() { fallback.to_string() } else { kept.join(":") });
                }
            }
        }
    }

    /// Launch and judge: exit 0 means it worked; a launcher still running after a moment
    /// (a browser started directly) also counts; any other exit means try the next one.
    fn attempt(program: &str, args: &[&str], url: &str) -> Result<(), String> {
        let mut cmd = Command::new(program);
        cmd.args(args).arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        clean(&mut cmd);
        let mut child = cmd.spawn().map_err(|e| format!("{program}: {e}"))?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(st)) if st.success() => return Ok(()),
                Ok(Some(st)) => return Err(format!("{program}: {st}")),
                Ok(None) if start.elapsed() > Duration::from_secs(4) => {
                    // Reap it in the background so it doesn't linger as a zombie.
                    std::thread::spawn(move || child.wait());
                    return Ok(());
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => return Err(format!("{program}: {e}")),
            }
        }
    }

    pub fn open(url: &str) -> Result<(), String> {
        let mut tries: Vec<(String, Vec<&str>)> = vec![
            ("xdg-open".into(), vec![]),
            ("gio".into(), vec!["open"]),
            ("kde-open".into(), vec![]),
            ("kde-open5".into(), vec![]),
            ("exo-open".into(), vec!["--launch", "WebBrowser"]),
            ("gnome-open".into(), vec![]),
        ];
        // $BROWSER may be a colon-separated list of commands.
        if let Ok(b) = std::env::var("BROWSER") {
            for p in b.split(':').filter(|p| !p.is_empty() && !p.contains("%s")) {
                tries.push((p.to_string(), vec![]));
            }
        }
        for p in ["x-www-browser", "sensible-browser", "firefox", "google-chrome", "chromium", "chromium-browser", "brave-browser", "microsoft-edge"] {
            tries.push((p.into(), vec![]));
        }
        let mut errors = Vec::new();
        for (p, args) in &tries {
            match attempt(p, args, url) {
                Ok(()) => return Ok(()),
                Err(e) => errors.push(e),
            }
        }
        Err(format!("No browser could be opened ({})", errors.join("; ")))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut b = tauri::Builder::default()
        .plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .plugin(fbnative::init());
    #[cfg(desktop)]
    {
        b = b.plugin(tauri_plugin_updater::Builder::new().build());
    }
    #[cfg(mobile)]
    {
        b = b.plugin(tauri_plugin_biometric::init());
    }
    b.setup(|app| {
        update::finish_pending(app.handle());
        Ok(())
    })
    .invoke_handler(tauri::generate_handler![
        load_file,
        save_file,
        http_request,
        open_link,
        update::install_info,
        update::update_check,
        update::update_download,
        update::update_install,
        update::self_verify,
    ])
    .run(tauri::generate_context!())
    .expect("error while running FluidBudgeting");
}
