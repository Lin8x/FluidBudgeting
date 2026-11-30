//! UniFFI bindings for the native SwiftUI app. Mirrors the WASM wrapper so every
//! platform drives the same `App::call` JSON command surface.

use fluidbudgeting_core::App;
use std::sync::Mutex;

uniffi::setup_scaffolding!();

#[derive(Debug, uniffi::Error)]
pub enum CoreError {
    Failed { message: String },
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::Failed { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for CoreError {}

fn err(message: String) -> CoreError {
    CoreError::Failed { message }
}

#[derive(uniffi::Object)]
pub struct FluidCore {
    app: Mutex<App>,
}

#[uniffi::export]
impl FluidCore {
    #[uniffi::constructor]
    pub fn new(vault: Option<Vec<u8>>, guard: Option<String>, node: u64) -> Result<Self, CoreError> {
        let app = App::new(vault.as_deref(), guard.as_deref(), node).map_err(err)?;
        Ok(Self { app: Mutex::new(app) })
    }

    pub fn status(&self, now: u64) -> String {
        serde_json::to_string(&self.app.lock().unwrap().status(now)).unwrap_or_default()
    }

    pub fn create(&self, pass: String, now: u64, sample: bool) -> Result<(), CoreError> {
        self.app.lock().unwrap().create(&pass, now, sample).map_err(err)
    }

    pub fn unlock(&self, pass: String, now: u64) -> Result<(), CoreError> {
        self.app.lock().unwrap().unlock(&pass, now).map_err(err)
    }

    pub fn unlock_with_token(&self, token: String, now: u64) -> Result<(), CoreError> {
        self.app.lock().unwrap().unlock_with_token(&token, now).map_err(err)
    }

    pub fn lock(&self) {
        self.app.lock().unwrap().lock();
    }

    pub fn call(&self, cmd: String, now: u64) -> String {
        self.app.lock().unwrap().call(&cmd, now)
    }

    /// Encrypted vault bytes to persist, or nil when nothing changed.
    pub fn take_vault(&self) -> Option<Vec<u8>> {
        self.app.lock().unwrap().take_vault_bytes()
    }

    pub fn guard(&self) -> String {
        self.app.lock().unwrap().guard_json()
    }

    pub fn erase(&self) {
        self.app.lock().unwrap().erase();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let c = FluidCore::new(None, None, 7).unwrap();
        c.create("correct horse".into(), 1_700_000_000_000, true).unwrap();
        let out = c.call(r#"{"cmd":"overview"}"#.into(), 1_700_000_000_000);
        assert!(out.contains("net_worth") || out.contains("ok"), "{out}");
        let bytes = c.take_vault().unwrap();
        c.lock();
        let d = FluidCore::new(Some(bytes), None, 8).unwrap();
        d.unlock("correct horse".into(), 1_700_000_000_000).unwrap();
    }
}

// ---------- helpers the Swift app shares with the core (schedules, retention, updates) ----------

use fluidbudgeting_core::{backup, schedule};

/// Fill the optional fields the apps leave out, so the core's schedule type parses.
fn schedule_from(json: &str) -> Option<schedule::BackupSchedule> {
    let mut v: serde_json::Value = serde_json::from_str(json).ok()?;
    let o = v.as_object_mut()?;
    for (k, d) in [("n", 1), ("hour", 3), ("minute", 0), ("weekday", 6), ("day", 1)] {
        o.entry(k).or_insert(serde_json::json!(d));
    }
    o.entry("expr").or_insert(serde_json::json!("0 3 * * *"));
    serde_json::from_value(v).ok()
}

/// Whether a backup destination should run now: due by its schedule and past its retry backoff.
#[uniffi::export]
pub fn backup_due(schedule_json: String, last_ok_ms: u64, failures: u32, last_try_ms: u64, now_ms: u64) -> bool {
    let Some(s) = schedule_from(&schedule_json) else { return false };
    let retry_ok = failures == 0 || now_ms.saturating_sub(last_try_ms) >= schedule::retry_delay(failures);
    retry_ok && schedule::backup_due(&s, last_ok_ms, now_ms)
}

/// Which backup files to delete under the retention rules.
#[uniffi::export]
pub fn backup_prune(names: Vec<String>, retention_json: String) -> Vec<String> {
    let r: backup::Retention = serde_json::from_str(&retention_json).unwrap_or_default();
    // fluidbudgeting-2026-11-30T10-00-00Z.fbbackup -> 2026-11-30T10-00-00
    let stamp = |n: &str| n.trim_start_matches("fluidbudgeting-").trim_end_matches(".fbbackup").to_string();
    let stamps: Vec<String> = names.iter().map(|n| stamp(n)).collect();
    let del = backup::prune(&stamps, &r);
    names.into_iter().filter(|n| del.contains(&stamp(n))).collect()
}

/// Whether the daily (or weekly) update check is due, with per-install jitter.
#[uniffi::export]
pub fn update_due(interval: String, last_check_ms: u64, install_id: u64, now_ms: u64) -> bool {
    let p = schedule::UpdatePrefs {
        interval: serde_json::from_value(serde_json::json!(interval)).unwrap_or_default(),
        last_check_ms,
        ..Default::default()
    };
    schedule::update_due(&p, install_id, now_ms)
}

#[uniffi::export]
pub fn version_newer(candidate: String, current: String) -> bool {
    schedule::newer(&candidate, &current)
}

#[uniffi::export]
pub fn core_version() -> String {
    fluidbudgeting_core::VERSION.to_string()
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn helpers() {
        assert!(backup_due(r#"{"every":"days"}"#.into(), 0, 0, 0, 10 * 86_400_000 + 4 * 3_600_000));
        assert!(!backup_due(r#"{"every":"hours","n":1}"#.into(), 1000, 3, 999_000, 1_000_000));
        let names: Vec<String> = (1..=5).map(|d| format!("fluidbudgeting-2026-11-0{d}T03-00-00Z.fbbackup")).collect();
        let del = backup_prune(names, r#"{"keep_last":2}"#.into());
        assert_eq!(del.len(), 3);
        assert!(del.iter().all(|n| !n.contains("11-05") && !n.contains("11-04")));
        assert!(version_newer("0.2.0".into(), "0.1.9".into()));
        assert!(update_due("daily".into(), 0, 1, 3 * 86_400_000));
    }
}
