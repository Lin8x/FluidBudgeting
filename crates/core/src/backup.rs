//! Backup archives: one versioned file, zstd-compressed, optionally encrypted with a
//! passphrase (Argon2id + AES-256-GCM).
//!
//! ```text
//! "FBBACKUP" | version u16 | flags u16 (1 = encrypted) | [salt 16] | body
//! body = zstd(JSON Archive)          (plain)
//!      = nonce 12 | AES-GCM(zstd(..)) (encrypted)
//! ```

use crate::ledger::Ledger;
use crate::store::{Conflict, Op};
use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u16 = 1;
const MAGIC: &[u8; 8] = b"FBBACKUP";

#[derive(Serialize, Deserialize, Debug)]
pub struct Archive {
    pub format: u16,
    pub app_version: String,
    pub created: String,
    pub schema: u32,
    pub ops: Vec<Op>,
    #[serde(default)]
    pub conflicts: Vec<Conflict>,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub ok: bool,
    pub encrypted: bool,
    pub format: u16,
    pub created: String,
    pub app_version: String,
    pub accounts: usize,
    pub transactions: usize,
    pub error: Option<String>,
}

pub fn create(l: &Ledger, created: &str, passphrase: Option<&str>) -> Vec<u8> {
    let a = Archive {
        format: FORMAT_VERSION,
        app_version: crate::VERSION.into(),
        created: created.into(),
        schema: l.schema,
        ops: l.store.snapshot_ops(),
        conflicts: l.store.conflicts.values().cloned().collect(),
    };
    let z = crate::compress(&serde_json::to_vec(&a).expect("serialize"));
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    match passphrase.filter(|p| !p.is_empty()) {
        None => {
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&z);
        }
        Some(p) => {
            out.extend_from_slice(&1u16.to_le_bytes());
            let salt: [u8; 16] = crate::vault::random();
            let key = crate::kdf(p, &salt);
            out.extend_from_slice(&salt);
            out.extend_from_slice(&crate::seal(&key, &z));
        }
    }
    out
}

pub fn is_encrypted(b: &[u8]) -> bool {
    b.len() > 12 && &b[..8] == MAGIC && u16::from_le_bytes([b[10], b[11]]) & 1 == 1
}

pub fn open(b: &[u8], passphrase: Option<&str>) -> Result<Archive, String> {
    if b.len() < 12 || &b[..8] != MAGIC {
        return Err("Not a FluidBudgeting backup".into());
    }
    let ver = u16::from_le_bytes([b[8], b[9]]);
    if ver > FORMAT_VERSION {
        return Err(format!("This backup was made by a newer version (format {ver}). Update the app to restore it."));
    }
    let z = if is_encrypted(b) {
        let p = passphrase.ok_or("This backup is encrypted. Enter its passphrase.")?;
        let salt = b.get(12..28).ok_or("Backup is truncated")?;
        let key = crate::kdf(p, salt);
        crate::open_sealed(&key, &b[28..]).ok_or("Wrong passphrase, or the backup is damaged")?
    } else {
        b[12..].to_vec()
    };
    let json = crate::decompress(&z).map_err(|_| "Backup is damaged (decompression failed)")?;
    serde_json::from_slice(&json).map_err(|e| format!("Backup is damaged: {e}"))
}

/// Integrity check and dry-run: opens the archive and rebuilds the ledger in memory,
/// without touching current data.
pub fn verify(b: &[u8], passphrase: Option<&str>) -> Check {
    match open(b, passphrase) {
        Ok(a) => {
            let l = restore_archive(&a, 0);
            Check {
                ok: true,
                encrypted: is_encrypted(b),
                format: a.format,
                created: a.created,
                app_version: a.app_version,
                accounts: l.accounts().len(),
                transactions: l.store.live(crate::model::TXN).count(),
                error: None,
            }
        }
        Err(e) => Check {
            ok: false,
            encrypted: is_encrypted(b),
            format: 0,
            created: String::new(),
            app_version: String::new(),
            accounts: 0,
            transactions: 0,
            error: Some(e),
        },
    }
}

pub fn restore_archive(a: &Archive, node: u64) -> Ledger {
    let mut l = Ledger::new(node);
    l.schema = a.schema;
    l.store.apply_remote(&a.ops, 0);
    l.store.conflicts = a.conflicts.iter().map(|c| (c.id.clone(), c.clone())).collect();
    l.migrate(0);
    l
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Retention {
    /// Keep the newest N (0 = unlimited).
    pub keep_last: usize,
    pub daily: usize,
    pub weekly: usize,
    pub monthly: usize,
}

/// Which backups to delete. `dates` are `YYYY-MM-DD...` timestamps (sortable), any order.
pub fn prune(dates: &[String], r: &Retention) -> Vec<String> {
    let mut d: Vec<&String> = dates.iter().collect();
    d.sort_by(|a, b| b.cmp(a));
    let gfs = r.daily + r.weekly + r.monthly > 0;
    let mut keep = std::collections::HashSet::new();
    if r.keep_last > 0 {
        keep.extend(d.iter().take(r.keep_last).cloned());
    }
    if gfs {
        let mut pick = |n: usize, key: &dyn Fn(&str) -> String| {
            let mut seen = std::collections::HashSet::new();
            for x in &d {
                if seen.len() >= n {
                    break;
                }
                if seen.insert(key(x)) {
                    keep.insert(*x);
                }
            }
        };
        pick(r.daily, &|s| s[..10.min(s.len())].to_string());
        pick(r.weekly, &|s| {
            let days = crate::date::parse(s).unwrap_or(0);
            ((days - crate::date::weekday(days) as i64) / 7).to_string()
        });
        pick(r.monthly, &|s| s[..7.min(s.len())].to_string());
    }
    if r.keep_last == 0 && !gfs {
        return vec![];
    }
    d.into_iter().filter(|x| !keep.contains(x)).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn ledger() -> Ledger {
        let mut l = Ledger::with_defaults(1, 10);
        l.put(10, ACCOUNT, "a", &Account { id: "a".into(), name: "Checking".into(), kind: "checking".into(), balance: 12_345, ..Default::default() });
        l
    }

    #[test]
    fn plain_and_encrypted_roundtrip() {
        let l = ledger();
        for pass in [None, Some("hunter2 battery staple")] {
            let b = create(&l, "2026-11-30T10:00:00Z", pass);
            assert_eq!(is_encrypted(&b), pass.is_some());
            let c = verify(&b, pass);
            assert!(c.ok, "{:?}", c.error);
            assert_eq!(c.accounts, 1);
            let r = restore_archive(&open(&b, pass).unwrap(), 2);
            assert_eq!(r.accounts()[0].balance, 12_345);
        }
        let b = create(&l, "x", Some("right"));
        assert!(!verify(&b, Some("wrong")).ok);
        let mut damaged = create(&l, "x", None);
        let n = damaged.len();
        damaged[n - 5] ^= 0xff;
        damaged.truncate(n - 3);
        assert!(!verify(&damaged, None).ok);
    }

    #[test]
    fn retention_rules() {
        let dates: Vec<String> = (1..=40).map(|i| crate::date::format(crate::date::parse("2026-10-01").unwrap() + i)).collect();
        let del = prune(&dates, &Retention { keep_last: 5, ..Default::default() });
        assert_eq!(del.len(), 35);
        let del = prune(&dates, &Retention { daily: 7, weekly: 4, monthly: 3, keep_last: 0 });
        let kept: Vec<_> = dates.iter().filter(|d| !del.contains(d)).collect();
        assert!(kept.len() >= 7 && kept.len() <= 14, "{}", kept.len());
        assert!(kept.contains(&&"2026-11-10".to_string()));
        assert!(prune(&dates, &Retention::default()).is_empty());
    }
}
