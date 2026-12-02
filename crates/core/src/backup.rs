//! Backup archives: one versioned file, zstd-compressed, encrypted with a passphrase by
//! default.
//!
//! Format 2:
//! ```text
//! "FBBACKUP" | version u16 = 2 | flags u16 (bit 0 = encrypted)
//! plain:     zstd(JSON Archive)
//! encrypted: kdf u8 (1 = Argon2id) | m_cost u32 | t_cost u32 | p_cost u32 | salt [16]
//!            | envelope: "FBX" | 1 | alg (1 = XChaCha20-Poly1305) | key id [8] | nonce [24]
//!                        | ciphertext of zstd(JSON Archive) | tag [16]
//! ```
//! Everything before the ciphertext is authenticated, so a changed header is caught. The
//! key id lets a restore say "wrong passphrase" rather than "damaged" before decrypting.
//!
//! Format 1 (`version = 1`): `[salt 16] | nonce 12 | AES-256-GCM(zstd(..))`, with the Argon2id
//! settings of the platform that made it (not stored). Still restored, trying both the
//! native and the browser settings.

use crate::crypto::{self, KdfParams};
use crate::ledger::Ledger;
use crate::store::{Conflict, Op};
use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u16 = 2;
const MAGIC: &[u8; 8] = b"FBBACKUP";
const KDF_ARGON2ID: u8 = 1;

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
    /// Fingerprint of the key the backup needs (format 2, encrypted), as hex.
    pub key_id: Option<String>,
    pub error: Option<String>,
}

pub fn create(l: &Ledger, created: &str, passphrase: Option<&str>) -> Vec<u8> {
    create_with(l, created, passphrase, KdfParams::current())
}

pub fn create_with(l: &Ledger, created: &str, passphrase: Option<&str>, params: KdfParams) -> Vec<u8> {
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
            out.push(KDF_ARGON2ID);
            out.extend_from_slice(&params.to_bytes());
            let salt: [u8; 16] = crate::vault::random();
            out.extend_from_slice(&salt);
            let key = crypto::argon2id(p, &salt, params);
            let sealed = crypto::seal(&key, &z, &out);
            out.extend_from_slice(&sealed);
        }
    }
    out
}

pub fn is_encrypted(b: &[u8]) -> bool {
    b.len() > 12 && &b[..8] == MAGIC && u16::from_le_bytes([b[10], b[11]]) & 1 == 1
}

fn version_of(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[8], b[9]])
}

/// Where the encrypted body starts in a format-2 backup.
const V2_HEADER: usize = 12 + 1 + 12 + 16;

/// The key fingerprint of an encrypted format-2 backup.
pub fn key_id(b: &[u8]) -> Option<[u8; 8]> {
    (b.len() > V2_HEADER && &b[..8] == MAGIC && version_of(b) >= 2 && is_encrypted(b)).then(|| crypto::envelope_key_id(&b[V2_HEADER..])).flatten()
}

pub fn open(b: &[u8], passphrase: Option<&str>) -> Result<Archive, String> {
    if b.len() < 12 || &b[..8] != MAGIC {
        return Err("Not a FluidBudgeting backup".into());
    }
    let ver = version_of(b);
    if ver > FORMAT_VERSION || ver == 0 {
        return Err(format!("This backup was made by a newer version (format {ver}). Update the app to restore it."));
    }
    let z = if !is_encrypted(b) {
        b[12..].to_vec()
    } else {
        let p = passphrase.filter(|p| !p.is_empty()).ok_or("This backup is encrypted. Enter its passphrase.")?;
        if ver == 1 {
            let salt = b.get(12..28).ok_or("Backup is truncated")?;
            // Format 1 didn't store its Argon2id settings: try this platform's first.
            let mut tries = vec![KdfParams::legacy_for_platform(), KdfParams::LEGACY_NATIVE, KdfParams::LEGACY_WEB];
            tries.dedup();
            tries
                .into_iter()
                .find_map(|params| crypto::legacy_open(&crypto::argon2id(p, salt, params), &b[28..]))
                .ok_or("Wrong passphrase, or the backup is damaged")?
        } else {
            let head = b.get(..V2_HEADER).ok_or("Backup is truncated")?;
            if head[12] != KDF_ARGON2ID {
                return Err("This backup uses a key setup this version doesn't know. Update the app to restore it.".into());
            }
            let params = KdfParams::from_bytes(&head[13..25]).filter(|p| p.sane()).ok_or("Backup header is damaged")?;
            let key = crypto::argon2id(p, &head[25..41], params);
            crypto::open(&key, &b[V2_HEADER..], head).map_err(|e| match e {
                crypto::OpenError::WrongKey => "Wrong passphrase".to_string(),
                crypto::OpenError::Unsupported(..) => "This backup was encrypted by a newer version. Update the app to restore it.".to_string(),
                _ => "The backup is damaged or was changed".to_string(),
            })?
        }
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
                key_id: key_id(b).map(|k| k.iter().map(|x| format!("{x:02x}")).collect()),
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
            key_id: key_id(b).map(|k| k.iter().map(|x| format!("{x:02x}")).collect()),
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

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn format_2_header_and_tampering() {
        let l = ledger();
        let b = create(&l, "x", Some("tulip orbit kettle"));
        assert_eq!(version_of(&b), 2);
        assert!(key_id(&b).is_some());
        assert!(verify(&b, Some("tulip orbit kettle")).key_id.is_some());
        assert_eq!(open(&b, Some("wrong")).unwrap_err(), "Wrong passphrase");
        // Any change to the header or body is caught.
        for i in [12usize, 14, 30, V2_HEADER + 2, V2_HEADER + 20, b.len() - 1] {
            let mut bad = b.clone();
            bad[i] ^= 1;
            assert!(open(&bad, Some("tulip orbit kettle")).is_err(), "byte {i}");
        }
        // A newer format is refused clearly.
        let mut newer = b.clone();
        newer[8] = 9;
        assert!(open(&newer, Some("tulip orbit kettle")).unwrap_err().contains("newer"));
    }

    /// Backups written by v0.6.0 (format 1) still restore.
    #[test]
    fn format_1_backups_still_restore() {
        let enc = fixture("backup-v1-encrypted.fbbackup");
        assert_eq!(version_of(&enc), 1);
        assert!(is_encrypted(&enc));
        assert!(open(&enc, Some("wrong")).is_err());
        let a = open(&enc, Some("old-backup-pass")).unwrap();
        let l = restore_archive(&a, 3);
        assert_eq!(l.setting("currency"), Some(serde_json::json!("EUR")));
        let plain = fixture("backup-v1-plain.fbbackup");
        assert!(verify(&plain, None).ok);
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
