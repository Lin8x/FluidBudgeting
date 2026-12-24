//! FluidBudgeting native shell (Windows, macOS, Linux, Android).
//!
//! The whole app (UI + Rust core compiled to WebAssembly) runs in the system webview.
//! This crate only adds what a browser can't do: private file storage, network calls
//! without CORS limits, and signed in-app updates. There is no background service,
//! no tray icon, and closing the window quits the app.

#[cfg(desktop)]
mod appicon;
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut b = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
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
        #[cfg(desktop)]
        appicon::set_app_icon,
        update::install_info,
        update::update_check,
        update::update_download,
        update::update_install,
        update::self_verify,
    ])
    .run(tauri::generate_context!())
    .expect("error while running FluidBudgeting");
}
