//! In-app updates for every native install method.
//!
//! * Direct downloads (.exe/.msi, .dmg, AppImage, .deb, .rpm): the Tauri updater
//!   (minisign-signed `latest.json`), plus our own check of the GPG-signed
//!   `SHA256SUMS` before anything is installed. `.deb`/`.rpm` installs ask for
//!   permission through PolicyKit.
//! * Portable .zip on Windows: download, verify, swap the executable, relaunch.
//! * Package managers: run that manager's own update command. Never touch its files.
//! * Android: download the APK, verify it, hand it to the system installer; Play,
//!   F-Droid and Obtainium installs hand off to that store.
//!
//! Before installing, the encrypted data file is copied aside. If the new version
//! can't start cleanly, the copy is still there to restore.

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

pub const REPO: &str = "Lin8x/FluidBudgeting";
const RELEASE_KEY: &str = include_str!("../release-key.asc");

#[derive(Serialize, Default)]
pub struct UpdateInfo {
    available: bool,
    current: String,
    version: Option<String>,
    notes: Option<String>,
    date: Option<String>,
    verification: Option<String>,
    method: String,
    command: Option<String>,
    error: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct InstallInfo {
    pub method: String,
    pub command: Option<String>,
}

fn current() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn exists(p: &str) -> bool {
    std::path::Path::new(p).exists()
}

/// How was this copy installed?
#[tauri::command]
pub fn install_info(app: AppHandle) -> InstallInfo {
    detect(&app)
}

fn detect(app: &AppHandle) -> InstallInfo {
    let m = |method: &str, cmd: Option<&str>| InstallInfo { method: method.into(), command: cmd.map(String::from) };
    #[cfg(target_os = "android")]
    {
        use fbnative::NativeExt;
        let src = app.native().install_source().map(|s| s.installer).unwrap_or_default();
        return match src.as_str() {
            "com.android.vending" => m("play", Some("https://play.google.com/store/apps/details?id=io.github.lin8x.fluidbudgeting")),
            "org.fdroid.fdroid" | "org.fdroid.basic" | "com.looker.droidify" | "org.fdroid.fdroid.privileged" => {
                m("fdroid", Some("https://f-droid.org/packages/io.github.lin8x.fluidbudgeting/"))
            }
            "dev.imranr.obtainium" | "dev.imranr.obtainium.fdroid" => m("obtainium", Some("obtainium://app/https%3A%2F%2Fgithub.com%2FLin8x%2FFluidBudgeting")),
            _ => m("apk", None),
        };
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        let exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let lower = exe.to_lowercase();
        if lower.starts_with("/nix/store/") {
            return m("nix", Some("nix profile upgrade fluidbudgeting  (or update your flake/NixOS config)"));
        }
        if std::env::var("FLATPAK_ID").is_ok() {
            return m("flatpak", Some("flatpak update -y io.github.lin8x.fluidbudgeting"));
        }
        if std::env::var("SNAP_NAME").is_ok() {
            return m("snap", Some("snap refresh fluidbudgeting"));
        }
        if std::env::var("APPIMAGE").is_ok() {
            return m("direct", None);
        }
        if lower.contains("\\scoop\\apps\\") {
            return m("scoop", Some("scoop update fluidbudgeting"));
        }
        if lower.contains("\\chocolatey\\") || exists("C:\\ProgramData\\chocolatey\\lib\\fluidbudgeting") {
            return m("chocolatey", Some("choco upgrade fluidbudgeting -y"));
        }
        if exe.ends_with(".exe") && std::path::Path::new(&exe).with_file_name("portable.txt").exists() {
            return m("portable", None);
        }
        if exists("/opt/homebrew/Caskroom/fluidbudgeting") || exists("/usr/local/Caskroom/fluidbudgeting") {
            return m("brew", Some("brew upgrade --cask lin8x/tap/fluidbudgeting"));
        }
        if cfg!(target_os = "linux") && exe.starts_with("/usr/") {
            if exists("/usr/share/licenses/fluidbudgeting-bin") || exists("/usr/share/licenses/fluidbudgeting") {
                return m("aur", Some("yay -Syu fluidbudgeting-bin"));
            }
            // Installed from our COPR / OBS repositories?
            if exists("/etc/yum.repos.d/_copr:copr.fedorainfracloud.org:lin8x:fluidbudgeting.repo") {
                return m("copr", Some("pkexec dnf upgrade -y fluidbudgeting"));
            }
            if std::fs::read_dir("/etc/zypp/repos.d").map(|d| d.flatten().any(|e| e.file_name().to_string_lossy().contains("fluidbudgeting"))).unwrap_or(false)
            {
                return m("obs", Some("pkexec zypper -n update fluidbudgeting"));
            }
            if exists("/etc/apt/sources.list.d/fluidbudgeting.list") {
                return m("apt", Some("pkexec apt-get install -y --only-upgrade fluidbudgeting"));
            }
            // A .deb/.rpm installed directly: the Tauri updater installs the new
            // package through PolicyKit.
            return m("direct", None);
        }
        if lower.contains("appdata\\local\\fluidbudgeting") {
            return m("script", None); // install.ps1: verified in-place swap, like the portable zip
        }
        if lower.contains(".local/share/fluidbudgeting") {
            // install.sh: run the copy it left next to the app; it verifies GPG + SHA-256 itself.
            let dir = std::path::Path::new(&exe).parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            return m("script-sh", Some(&format!("sh {dir}/install.sh")));
        }
        m("direct", None)
    }
}

fn endpoint(channel: &str) -> String {
    if channel == "beta" {
        "https://lin8x.github.io/FluidBudgeting/updates/beta.json".to_string()
    } else {
        format!("https://github.com/{REPO}/releases/latest/download/latest.json")
    }
}

// ---------- GPG verification of SHA256SUMS ----------

pub fn key_configured() -> bool {
    RELEASE_KEY.contains("BEGIN PGP PUBLIC KEY BLOCK")
}

/// Verify `SHA256SUMS.asc` over `SHA256SUMS` with the embedded release key, then return
/// the expected hash for `file`.
pub fn verify_sums(sums: &str, asc: &str, file: &str) -> Result<String, String> {
    verify_sums_with(RELEASE_KEY, sums, asc, file)
}

pub fn verify_sums_with(release_key: &str, sums: &str, asc: &str, file: &str) -> Result<String, String> {
    use pgp::composed::{Deserializable, SignedPublicKey, StandaloneSignature};
    let (key, _) = SignedPublicKey::from_string(release_key).map_err(|e| format!("release key: {e}"))?;
    let (sig, _) = StandaloneSignature::from_string(asc).map_err(|e| format!("signature: {e}"))?;
    let ok = sig.verify(&key, sums.as_bytes()).is_ok() || key.public_subkeys.iter().any(|sk| sig.verify(sk, sums.as_bytes()).is_ok());
    if !ok {
        return Err("SHA256SUMS is not signed by the FluidBudgeting release key".into());
    }
    sums.lines()
        .filter_map(|l| l.split_once(char::is_whitespace))
        .find(|(_, name)| name.trim().trim_start_matches('*') == file)
        .map(|(h, _)| h.to_lowercase())
        .ok_or_else(|| format!("{file} is not listed in SHA256SUMS"))
}

async fn fetch_text(url: &str) -> Result<String, String> {
    let r = crate::client().get(url).send().await.map_err(|e| e.without_url().to_string())?;
    if !r.status().is_success() {
        return Err(format!("{} for {url}", r.status()));
    }
    r.text().await.map_err(|e| e.to_string())
}

/// Checks a downloaded release file. "pending" means no release key is compiled in
/// (a development build); updates then rely on the updater's minisign signature only.
async fn verify_download(version: &str, file: &str, bytes: &[u8]) -> Result<&'static str, String> {
    if !key_configured() {
        return Ok("pending");
    }
    let base = format!("https://github.com/{REPO}/releases/download/v{version}");
    let sums = fetch_text(&format!("{base}/SHA256SUMS")).await?;
    let asc = fetch_text(&format!("{base}/SHA256SUMS.asc")).await?;
    let want = verify_sums(&sums, &asc, file)?;
    let got = hex::encode(Sha256::digest(bytes));
    if got != want {
        return Err(format!("Checksum mismatch for {file}"));
    }
    Ok("verified")
}

// ---------- data backup before installing ----------

fn backup_data(app: &AppHandle, to: &str) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let vault = dir.join("vault.fbv");
    if vault.exists() {
        let bdir = dir.join("pre-update");
        std::fs::create_dir_all(&bdir).map_err(|e| e.to_string())?;
        std::fs::copy(&vault, bdir.join(format!("vault-before-{to}.fbv"))).map_err(|e| e.to_string())?;
        // Keep the 3 newest.
        let mut olds: Vec<_> = std::fs::read_dir(&bdir).map_err(|e| e.to_string())?.flatten().collect();
        olds.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
        while olds.len() > 3 {
            let _ = std::fs::remove_file(olds.remove(0).path());
        }
    }
    std::fs::write(dir.join("update-state.json"), serde_json::json!({ "from": current(), "to": to }).to_string()).map_err(|e| e.to_string())
}

/// Called on launch: clears the "update in progress" marker once the new version runs.
pub fn finish_pending(app: &AppHandle) {
    if let Ok(dir) = app.path().app_data_dir() {
        let p = dir.join("update-state.json");
        if let Ok(s) = std::fs::read_to_string(&p) {
            let v: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
            if v["to"].as_str() == Some(&current()) {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

// ---------- commands ----------

#[tauri::command]
pub async fn update_check(app: AppHandle, channel: String) -> UpdateInfo {
    let info = detect(&app);
    let mut out = UpdateInfo { current: current(), method: info.method.clone(), command: info.command.clone(), ..Default::default() };
    match check_inner(&app, &channel, &info, &mut out).await {
        Ok(()) => out,
        Err(e) => {
            out.error = Some(e);
            out
        }
    }
}

#[cfg(desktop)]
async fn check_inner(app: &AppHandle, channel: &str, _info: &InstallInfo, out: &mut UpdateInfo) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let u = app
        .updater_builder()
        .endpoints(vec![endpoint(channel).parse::<tauri::Url>().map_err(|e| e.to_string())?])
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    if let Some(up) = u.check().await.map_err(|e| e.to_string())? {
        out.available = true;
        out.version = Some(up.version.clone());
        out.notes = up.body.clone();
        out.date = up.date.map(|d| d.to_string());
        out.verification = Some("pending".into()); // verified during install, before anything changes
    }
    Ok(())
}

#[cfg(mobile)]
async fn check_inner(_app: &AppHandle, channel: &str, info: &InstallInfo, out: &mut UpdateInfo) -> Result<(), String> {
    let rel = android::latest(channel).await?;
    let v = rel["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    if fluidbudgeting_newer(&v, &current()) {
        out.available = true;
        out.version = Some(v);
        out.notes = rel["body"].as_str().map(String::from);
        out.date = rel["published_at"].as_str().map(String::from);
        out.verification = Some("pending".into());
        if info.method != "apk" {
            out.command = info.command.clone();
        }
    }
    Ok(())
}

#[cfg_attr(desktop, allow(dead_code))]
/// Semver-ish comparison (pre-releases sort before their release).
pub fn fluidbudgeting_newer(candidate: &str, cur: &str) -> bool {
    let parse = |v: &str| -> (Vec<u64>, Option<String>) {
        let (c, p) = v.split_once('-').map(|(a, b)| (a, Some(b.to_string()))).unwrap_or((v, None));
        (c.split('.').map(|x| x.parse().unwrap_or(0)).collect(), p)
    };
    let (a, ap) = parse(candidate);
    let (b, bp) = parse(cur);
    a > b || (a == b && matches!((ap, bp), (None, Some(_))))
}

/// "Download automatically, then ask before installing": fetch and verify now.
#[tauri::command]
pub async fn update_download(app: AppHandle, channel: String) -> Result<(), String> {
    let _ = (&app, &channel);
    Ok(()) // The updater caches nothing between runs; install downloads and verifies in one step.
}

#[tauri::command]
pub async fn update_install(app: AppHandle, channel: String) -> Result<(), String> {
    let info = detect(&app);
    match info.method.as_str() {
        "direct" | "script" | "apk" | "portable" => {}
        "play" | "fdroid" | "obtainium" => {
            use tauri_plugin_opener::OpenerExt;
            return app.opener().open_url(info.command.unwrap_or_default(), None::<&str>).map_err(|e| e.to_string());
        }
        _ => return run_manager(&app, &info).await,
    }
    install_direct(&app, &channel, &info).await
}

/// Run the package manager's own update command and stream its output as progress.
async fn run_manager(app: &AppHandle, info: &InstallInfo) -> Result<(), String> {
    #[cfg(desktop)]
    {
        let cmd = info.command.clone().ok_or("No update command for this install")?;
        if info.method == "nix" {
            return Err(format!("Nix installs are updated by Nix: {cmd}"));
        }
        let cmd = cmd.split("  (").next().unwrap_or(&cmd).to_string();
        let mut parts = cmd.split_whitespace();
        let prog = parts.next().ok_or("empty command")?;
        let args: Vec<&str> = parts.collect();
        let _ = app.emit("update-progress", 10);
        let out = std::process::Command::new(prog).args(&args).output().map_err(|e| format!("Couldn't run {prog}: {e}"))?;
        let _ = app.emit("update-progress", 100);
        if !out.status.success() {
            return Err(format!("{prog} failed: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("")));
        }
        app.restart();
    }
    #[cfg(mobile)]
    {
        let _ = (app, info);
        Err("Not supported".into())
    }
}

#[cfg(desktop)]
async fn install_direct(app: &AppHandle, channel: &str, info: &InstallInfo) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let u = app
        .updater_builder()
        .endpoints(vec![endpoint(channel).parse::<tauri::Url>().map_err(|e| e.to_string())?])
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    let up = u.check().await.map_err(|e| e.to_string())?.ok_or("Already up to date")?;
    let version = up.version.clone();
    if info.method == "portable" || (cfg!(windows) && info.method == "script") {
        return portable::install(app, &version).await;
    }
    let file = up.download_url.path_segments().and_then(|mut s| s.next_back()).unwrap_or("").to_string();
    let total = std::sync::atomic::AtomicU64::new(0);
    let h = app.clone();
    let bytes = up
        .download(
            move |chunk, len| {
                let done = total.fetch_add(chunk as u64, std::sync::atomic::Ordering::Relaxed) + chunk as u64;
                if let Some(l) = len {
                    let _ = h.emit("update-progress", (done * 100 / l.max(1)) as u32);
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    // The updater already checked the minisign signature. Also require the GPG-signed checksum.
    verify_download(&version, &file, &bytes).await?;
    backup_data(app, &version)?;
    up.install(bytes).map_err(|e| format!("Install failed, nothing was changed: {e}"))?;
    app.restart();
}

#[cfg(mobile)]
async fn install_direct(app: &AppHandle, channel: &str, _info: &InstallInfo) -> Result<(), String> {
    android::install(app, channel).await
}

/// Is this copy official? Android compares its signing certificate; desktop builds compare
/// their own executable with the signed checksum list of the release they claim to be.
#[tauri::command]
pub async fn self_verify(app: AppHandle) -> serde_json::Value {
    #[cfg(target_os = "android")]
    {
        use fbnative::NativeExt;
        let got = app.native().app_cert_sha256().map(|v| v.value).unwrap_or_default();
        let want = include_str!("../apk-cert-sha256.txt").trim();
        if want.contains("PENDING") {
            return serde_json::json!({"status": "unknown", "detail": got});
        }
        return serde_json::json!({"status": if got.eq_ignore_ascii_case(want) { "official" } else { "mismatch" }, "detail": got});
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        if !key_configured() {
            return serde_json::json!({"status": "source"});
        }
        // An AppImage is checked as the whole .AppImage file; everything else by its executable.
        let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
        let Some(exe) = appimage.clone().or_else(|| std::env::current_exe().ok()) else { return serde_json::json!({"status": "unknown"}) };
        let Ok(bytes) = std::fs::read(&exe) else { return serde_json::json!({"status": "unknown"}) };
        let got = hex::encode(Sha256::digest(&bytes));
        let base = format!("https://github.com/{REPO}/releases/download/v{}", current());
        let (Ok(sums), Ok(asc)) = (fetch_text(&format!("{base}/SHA256SUMS-binaries")).await, fetch_text(&format!("{base}/SHA256SUMS-binaries.asc")).await)
        else {
            return serde_json::json!({"status": "unknown", "detail": "offline or not an official release"});
        };
        let name = format!("{}-{}{}", std::env::consts::OS, std::env::consts::ARCH, if appimage.is_some() { "-appimage" } else { "" });
        match verify_sums(&sums, &asc, &name) {
            Ok(want) if want == got => serde_json::json!({"status": "official", "detail": got}),
            Ok(_) => serde_json::json!({"status": "mismatch", "detail": got}),
            Err(e) => serde_json::json!({"status": "unknown", "detail": e}),
        }
    }
}

#[cfg(desktop)]
mod portable {
    use super::*;
    /// Portable Windows build: download the zip, verify it, swap the executable
    /// (a running .exe can be renamed but not overwritten), relaunch.
    pub async fn install(app: &AppHandle, version: &str) -> Result<(), String> {
        let file = "FluidBudgeting-windows-x64-portable.zip";
        let url = format!("https://github.com/{REPO}/releases/download/v{version}/{file}");
        let bytes = crate::client().get(&url).send().await.map_err(|e| e.to_string())?.bytes().await.map_err(|e| e.to_string())?;
        verify_download(version, file, &bytes).await?;
        backup_data(app, version)?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).map_err(|e| e.to_string())?;
        let mut f = z.by_name("FluidBudgeting.exe").map_err(|e| e.to_string())?;
        let new = exe.with_extension("new");
        let mut out = std::fs::File::create(&new).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, &mut out).map_err(|e| e.to_string())?;
        drop(out);
        let old = exe.with_extension("old");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old).map_err(|e| e.to_string())?;
        if let Err(e) = std::fs::rename(&new, &exe) {
            let _ = std::fs::rename(&old, &exe); // roll back
            return Err(e.to_string());
        }
        app.restart();
    }
}

#[cfg(mobile)]
mod android {
    use super::*;

    pub async fn latest(channel: &str) -> Result<serde_json::Value, String> {
        let body = fetch_text(&format!("https://api.github.com/repos/{REPO}/releases?per_page=10")).await?;
        let list: Vec<serde_json::Value> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
        list.into_iter()
            .find(|r| !r["draft"].as_bool().unwrap_or(false) && (channel == "beta" || !r["prerelease"].as_bool().unwrap_or(false)))
            .ok_or_else(|| "No releases found".into())
    }

    pub async fn install(app: &AppHandle, channel: &str) -> Result<(), String> {
        use fbnative::NativeExt;
        let rel = latest(channel).await?;
        let version = rel["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
        let file = "FluidBudgeting.apk";
        let url = format!("https://github.com/{REPO}/releases/download/v{version}/{file}");
        let mut res = crate::client().get(&url).send().await.map_err(|e| e.to_string())?;
        let len = res.content_length().unwrap_or(0);
        let mut bytes = Vec::with_capacity(len as usize);
        while let Some(c) = res.chunk().await.map_err(|e| e.to_string())? {
            bytes.extend_from_slice(&c);
            if len > 0 {
                let _ = app.emit("update-progress", (bytes.len() as u64 * 100 / len) as u32);
            }
        }
        if verify_download(&version, file, &bytes).await? != "verified" {
            return Err("This build has no release key, so it can't verify updates. Install updates from GitHub.".into());
        }
        backup_data(app, &version)?;
        let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("updates");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(file);
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
        app.native().install_apk(path.to_string_lossy().to_string()).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    // Fixtures are made by `scripts/test.sh` with a throwaway key (never the release key).
    #[test]
    fn verifies_signed_sums_and_rejects_tampering() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let Ok(key) = std::fs::read_to_string(dir.join("test-key.asc")) else { return };
        let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
        let asc = std::fs::read_to_string(dir.join("SHA256SUMS.asc")).unwrap();
        let h = super::verify_sums_with(&key, &sums, &asc, "FluidBudgeting.apk").unwrap();
        assert_eq!(h.len(), 64);
        let tampered = sums.replace(&h[..4], "0000");
        assert!(super::verify_sums_with(&key, &tampered, &asc, "FluidBudgeting.apk").is_err());
        assert!(super::verify_sums_with(&key, &sums, &asc, "missing.bin").is_err());
    }

    #[test]
    fn versions() {
        assert!(super::fluidbudgeting_newer("1.0.1", "1.0.0"));
        assert!(super::fluidbudgeting_newer("1.0.0", "1.0.0-beta.1"));
        assert!(!super::fluidbudgeting_newer("1.0.0-beta.1", "1.0.0"));
    }
}
