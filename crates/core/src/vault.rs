//! Encrypted vault with two indistinguishable compartments.
//!
//! Format 2 (all little-endian):
//! ```text
//! "FBVAULT2"                      8   magic
//! flags u8, reserved [3]          4   flags bit 0: a slot may still be in format 1
//! m_cost, t_cost, p_cost          12  Argon2id parameters for format-2 slots
//! legacy m, t, p                  12  Argon2id parameters for format-1 slots (0 if none)
//! slot[0], slot[1]                2 x 88  salt(16) | nonce(24) | XChaCha20-Poly1305(master key)
//! payload[0], payload[1]          2 x (len u32 | nonce(24) | XChaCha20-Poly1305 ciphertext)
//! ```
//! Key hierarchy: passphrase -> Argon2id -> key-encryption key, which wraps a random master
//! key per compartment. The payload is encrypted with a key derived from the master key
//! (HKDF-SHA256, "fluidbudgeting vault payload v2"), so the master key never encrypts data
//! directly and other files can get keys of their own.
//!
//! Each passphrase unlocks one slot, and each slot opens its own payload. One slot holds
//! your real data, the other the decoy (or random filler when no decoy is set). Which is
//! which is chosen at random, and the two look identical on disk, so an observer can't tell
//! whether a decoy exists or which compartment a passphrase opened. That's also why the
//! payloads carry no visible header: the vault's version covers them.
//!
//! Format 1 (`"FBVAULT1"`, AES-256-GCM, 64 MiB Argon2id) is still read. A format-1 file is
//! converted the first time it's unlocked: the open slot is re-wrapped with the passphrase
//! just typed, and the other slot is kept as it was (padded to the new size) until its own
//! passphrase is used, because it can't be re-wrapped without it.

pub use crate::crypto::KdfParams;
use crate::crypto::{argon2id, legacy_open, subkey, xopen, xseal};
use zeroize::Zeroize;

const MAGIC1: &[u8; 8] = b"FBVAULT1";
const MAGIC2: &[u8; 8] = b"FBVAULT2";
const SLOT1_LEN: usize = 16 + 12 + 48;
const SLOT2_LEN: usize = 16 + 24 + 48;
const HEADER1_LEN: usize = 8 + 12 + 2 * SLOT1_LEN;
const HEADER2_LEN: usize = 8 + 4 + 12 + 12 + 2 * SLOT2_LEN;
const SLOT_AAD: &[u8] = b"FBVAULT2 slot";
const PAYLOAD_AAD: &[u8] = b"FBVAULT2 payload";
const PAYLOAD_INFO: &str = "fluidbudgeting vault payload v2";
/// Bytes a sealed payload adds on top of the packed data.
const OVERHEAD: usize = 24 + 16;
/// Payloads are padded up to size buckets (64 KiB, then +25% per step), so a real
/// and a decoy compartment of similar size end up exactly the same length.
const PAD_MIN: usize = 64 * 1024;

fn bucket(n: usize) -> usize {
    let mut b = PAD_MIN;
    while b < n {
        b += b / 4;
        b = b.div_ceil(4096) * 4096;
    }
    b
}

#[derive(Debug, PartialEq)]
pub enum VaultError {
    BadFormat,
    WrongPassphrase,
    Crypto,
}

impl std::fmt::Display for VaultError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            VaultError::BadFormat => "This isn't a FluidBudgeting vault, or it's damaged",
            VaultError::WrongPassphrase => "Wrong passphrase",
            VaultError::Crypto => "Encryption failed",
        })
    }
}

/// An unlocked compartment: which slot it is and its master key. Platforms may keep this
/// in the OS keychain behind biometrics to allow Face ID / fingerprint unlock.
#[derive(Clone)]
pub struct Unlocked {
    pub slot: usize,
    pub key: [u8; 32],
    /// The slot is still in format 1 and should be re-wrapped while the passphrase is known.
    pub legacy: bool,
}

impl Drop for Unlocked {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).expect("system random number generator");
    b
}

fn rand_vec(n: usize) -> Vec<u8> {
    let mut v = vec![0u8; n];
    getrandom::getrandom(&mut v).expect("rng");
    v
}

fn make_slot(pass: &str, master: &[u8; 32], p: KdfParams) -> Vec<u8> {
    let salt: [u8; 16] = random();
    let k = argon2id(pass, &salt, p);
    [salt.to_vec(), xseal(&k, SLOT_AAD, master)].concat()
}

/// Try to unwrap a format-2 slot.
fn open_slot(pass: &str, slot: &[u8], p: KdfParams) -> Option<[u8; 32]> {
    let k = argon2id(pass, slot.get(..16)?, p);
    xopen(&k, SLOT_AAD, slot.get(16..SLOT2_LEN)?).and_then(|mut v| {
        let r = v.as_slice().try_into().ok();
        v.zeroize();
        r
    })
}

/// Try to unwrap a format-1 slot (its first 76 bytes).
fn open_legacy_slot(pass: &str, slot: &[u8], p: KdfParams) -> Option<[u8; 32]> {
    let k = argon2id(pass, slot.get(..16)?, p);
    legacy_open(&k, slot.get(16..SLOT1_LEN)?).and_then(|mut v| {
        let r = v.as_slice().try_into().ok();
        v.zeroize();
        r
    })
}

fn seal_payload(master: &[u8; 32], packed: &[u8]) -> Vec<u8> {
    xseal(&subkey(master, PAYLOAD_INFO), PAYLOAD_AAD, packed)
}

/// Compress, then pad: `len u32 | zstd | random padding`.
fn pack(plain: &[u8], min_len: usize) -> Vec<u8> {
    let z = crate::compress(plain);
    let body = 4 + z.len();
    let target = bucket(body.max(min_len));
    let mut out = Vec::with_capacity(target);
    out.extend_from_slice(&(z.len() as u32).to_le_bytes());
    out.extend_from_slice(&z);
    out.extend_from_slice(&rand_vec(target - body));
    out
}

fn unpack(b: &[u8]) -> Option<Vec<u8>> {
    let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    crate::decompress(b.get(4..4 + n)?).ok()
}

pub struct Vault {
    /// Argon2id parameters for slots written from now on.
    pub params: KdfParams,
    /// Parameters for slots still in format 1, while there may be one.
    legacy: Option<KdfParams>,
    /// 1 until the file is converted.
    version: u8,
    slots: [Vec<u8>; 2],
    payloads: [Vec<u8>; 2],
    /// Slots known (this session) to be in format 2.
    known_v2: [bool; 2],
}

impl Vault {
    /// New vault holding `data` under `pass`. The other compartment is random filler.
    pub fn create(pass: &str, data: &[u8], params: KdfParams) -> (Vault, Unlocked) {
        let slot = (random::<1>()[0] & 1) as usize;
        let key: [u8; 32] = random();
        let mut v = Vault {
            params,
            legacy: None,
            version: 2,
            slots: [rand_vec(SLOT2_LEN), rand_vec(SLOT2_LEN)],
            payloads: [Vec::new(), Vec::new()],
            known_v2: [false; 2],
        };
        v.slots[slot] = make_slot(pass, &key, params);
        v.known_v2[slot] = true;
        let sealed = seal_payload(&key, &pack(data, 0));
        v.payloads[1 - slot] = rand_vec(sealed.len());
        v.payloads[slot] = sealed;
        (v, Unlocked { slot, key, legacy: false })
    }

    pub fn from_bytes(b: &[u8]) -> Result<Vault, VaultError> {
        let (version, params, legacy, slot_len, at) = if b.len() >= HEADER2_LEN && &b[..8] == MAGIC2 {
            let params = KdfParams::from_bytes(&b[12..24]).ok_or(VaultError::BadFormat)?;
            let legacy = if b[8] & 1 == 1 { Some(KdfParams::from_bytes(&b[24..36]).ok_or(VaultError::BadFormat)?) } else { None };
            (2, params, legacy, SLOT2_LEN, 36)
        } else if b.len() >= HEADER1_LEN && &b[..8] == MAGIC1 {
            (1, KdfParams::from_bytes(&b[8..20]).ok_or(VaultError::BadFormat)?, None, SLOT1_LEN, 20)
        } else {
            return Err(VaultError::BadFormat);
        };
        if !params.sane() || legacy.is_some_and(|l| !l.sane()) {
            return Err(VaultError::BadFormat);
        }
        let s0 = b[at..at + slot_len].to_vec();
        let s1 = b[at + slot_len..at + 2 * slot_len].to_vec();
        let mut at = at + 2 * slot_len;
        let mut payloads = [Vec::new(), Vec::new()];
        for p in payloads.iter_mut() {
            let n = u32::from_le_bytes(b.get(at..at + 4).ok_or(VaultError::BadFormat)?.try_into().unwrap()) as usize;
            *p = b.get(at + 4..at + 4 + n).ok_or(VaultError::BadFormat)?.to_vec();
            at += 4 + n;
        }
        Ok(Vault { params, legacy, version, slots: [s0, s1], payloads, known_v2: [false; 2] })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out;
        if self.version == 1 {
            out = MAGIC1.to_vec();
            out.extend_from_slice(&self.params.to_bytes());
        } else {
            out = MAGIC2.to_vec();
            out.extend_from_slice(&[self.legacy.is_some() as u8, 0, 0, 0]);
            out.extend_from_slice(&self.params.to_bytes());
            out.extend_from_slice(&self.legacy.map(|l| l.to_bytes()).unwrap_or([0; 12]));
        }
        out.extend_from_slice(&self.slots[0]);
        out.extend_from_slice(&self.slots[1]);
        for p in &self.payloads {
            out.extend_from_slice(&(p.len() as u32).to_le_bytes());
            out.extend_from_slice(p);
        }
        out
    }

    /// The on-disk format: 1 (old) or 2.
    pub fn version(&self) -> u8 {
        self.version
    }

    /// Try the passphrase against both slots. Every attempt runs whatever opens, so
    /// timing does not reveal which compartment opened.
    pub fn unlock(&self, pass: &str) -> Result<Unlocked, VaultError> {
        let attempt = |s: &Vec<u8>| -> (Option<[u8; 32]>, Option<[u8; 32]>) {
            if self.version == 1 {
                (None, open_legacy_slot(pass, s, self.params))
            } else {
                (open_slot(pass, s, self.params), self.legacy.and_then(|lp| open_legacy_slot(pass, s, lp)))
            }
        };
        // Both slots, in parallel where threads exist, so unlocking takes one key stretch.
        #[cfg(not(target_arch = "wasm32"))]
        let results: Vec<_> = std::thread::scope(|sc| {
            let hs: Vec<_> = self.slots.iter().map(|s| sc.spawn(move || attempt(s))).collect();
            hs.into_iter().map(|h| h.join().unwrap_or((None, None))).collect()
        });
        #[cfg(target_arch = "wasm32")]
        let results: Vec<_> = self.slots.iter().map(attempt).collect();
        let mut found: Option<Unlocked> = None;
        for (i, (v2, v1)) in results.into_iter().enumerate() {
            if found.is_some() {
                continue;
            }
            if let Some(key) = v2 {
                found = Some(Unlocked { slot: i, key, legacy: false });
            } else if let Some(key) = v1 {
                found = Some(Unlocked { slot: i, key, legacy: true });
            }
        }
        found.ok_or(VaultError::WrongPassphrase)
    }

    pub fn read(&self, u: &Unlocked) -> Result<Vec<u8>, VaultError> {
        let p = &self.payloads[u.slot];
        xopen(&subkey(&u.key, PAYLOAD_INFO), PAYLOAD_AAD, p).or_else(|| legacy_open(&u.key, p)).and_then(|p| unpack(&p)).ok_or(VaultError::WrongPassphrase)
    }

    /// Convert a format-1 file to format 2 in memory. Slots are kept as they are (padded),
    /// marked as possibly old, until each is re-wrapped with its passphrase.
    fn convert_to_v2(&mut self) {
        if self.version == 2 {
            return;
        }
        self.legacy = Some(self.params);
        self.params = KdfParams::current();
        for s in self.slots.iter_mut() {
            s.extend_from_slice(&rand_vec(SLOT2_LEN - SLOT1_LEN));
        }
        self.version = 2;
    }

    /// Re-wrap an old-format slot with the passphrase that just opened it (and convert the
    /// file if needed). Call right after `unlock`; returns whether the vault needs saving.
    pub fn upgrade(&mut self, u: &mut Unlocked, pass: &str) -> bool {
        let mut changed = false;
        if self.version < 2 {
            self.convert_to_v2();
            changed = true;
        }
        if u.legacy {
            self.slots[u.slot] = make_slot(pass, &u.key, self.params);
            u.legacy = false;
            changed = true;
        }
        self.known_v2[u.slot] = true;
        changed
    }

    /// Mark that no old-format slot remains (call from the real compartment when no decoy
    /// is set and the real slot has been upgraded).
    pub fn drop_legacy(&mut self, real: &Unlocked) -> bool {
        if self.version == 2 && self.known_v2[real.slot] && self.legacy.is_some() {
            self.legacy = None;
            return true;
        }
        false
    }

    /// Re-encrypt one compartment. The other compartment's bytes are left untouched
    /// (it can't be told apart from filler, so it can't be resized safely).
    pub fn write(&mut self, u: &Unlocked, data: &[u8]) {
        self.payloads[u.slot] = seal_payload(&u.key, &pack(data, 0));
    }

    /// Change the passphrase of the compartment that's open.
    pub fn rekey(&mut self, u: &Unlocked, new_pass: &str) {
        self.convert_to_v2();
        self.slots[u.slot] = make_slot(new_pass, &u.key, self.params);
        self.known_v2[u.slot] = true;
    }

    /// Set (or replace) the decoy: the other compartment gets `decoy_pass` and `decoy_data`.
    /// `current` is the decoy's compartment if it's known: its key is kept, so fingerprint
    /// unlock tied to the decoy survives a new passcode.
    /// Returns an error if the decoy passphrase is the same as the real one.
    pub fn set_decoy(&mut self, real: &Unlocked, decoy_pass: &str, decoy_data: &[u8], current: Option<&Unlocked>) -> Result<Unlocked, VaultError> {
        let s = &self.slots[real.slot];
        let same = if self.version == 1 {
            open_legacy_slot(decoy_pass, s, self.params).is_some()
        } else {
            open_slot(decoy_pass, s, self.params).is_some() || self.legacy.is_some_and(|lp| open_legacy_slot(decoy_pass, s, lp).is_some())
        };
        if same {
            return Err(VaultError::Crypto);
        }
        self.convert_to_v2();
        let other = 1 - real.slot;
        let key: [u8; 32] = current.filter(|c| c.slot == other && self.read(c).is_ok()).map_or_else(random, |c| c.key);
        self.slots[other] = make_slot(decoy_pass, &key, self.params);
        self.known_v2[other] = true;
        let d = Unlocked { slot: other, key, legacy: false };
        self.payloads[other] = seal_payload(&d.key, &pack(decoy_data, self.payloads[real.slot].len().saturating_sub(OVERHEAD)));
        self.drop_legacy(real);
        Ok(d)
    }

    /// Remove the decoy, replacing it with filler. Only possible from the real compartment.
    pub fn clear_decoy(&mut self, real: &Unlocked) {
        self.convert_to_v2();
        let other = 1 - real.slot;
        self.slots[other] = rand_vec(SLOT2_LEN);
        self.known_v2[other] = false;
        self.payloads[other] = rand_vec(self.payloads[real.slot].len());
        self.drop_legacy(real);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_unlock_roundtrip() {
        let (v, u) = Vault::create("correct horse", b"{\"real\":true}", KdfParams::insecure_test());
        let bytes = v.to_bytes();
        let v2 = Vault::from_bytes(&bytes).unwrap();
        assert_eq!(v2.unlock("wrong").err(), Some(VaultError::WrongPassphrase));
        let u2 = v2.unlock("correct horse").unwrap();
        assert_eq!(u2.slot, u.slot);
        assert_eq!(v2.read(&u2).unwrap(), b"{\"real\":true}");
        assert!(!bytes.windows(4).any(|w| w == b"real"));
    }

    #[test]
    fn decoy_opens_other_compartment_and_looks_alike() {
        let p = KdfParams::insecure_test();
        let (mut v, real) = Vault::create("real-pass", b"real data", p);
        let before = v.to_bytes().len();
        let d = v.set_decoy(&real, "decoy-pass", b"fake data", None).unwrap();
        assert_eq!(v.to_bytes().len(), before, "adding a decoy must not change the file size");
        let v = Vault::from_bytes(&v.to_bytes()).unwrap();
        let ud = v.unlock("decoy-pass").unwrap();
        assert_eq!(ud.slot, d.slot);
        assert_eq!(v.read(&ud).unwrap(), b"fake data");
        assert_eq!(v.read(&v.unlock("real-pass").unwrap()).unwrap(), b"real data");
        assert!(v.clone_set_same_pass_fails(&real));
    }

    impl Vault {
        fn clone_set_same_pass_fails(&self, real: &Unlocked) -> bool {
            let mut c = Vault::from_bytes(&self.to_bytes()).unwrap();
            c.set_decoy(real, "real-pass", b"x", None).is_err()
        }
    }

    #[test]
    fn writing_real_keeps_decoy() {
        let p = KdfParams::insecure_test();
        let (mut v, real) = Vault::create("a", b"1", p);
        v.set_decoy(&real, "b", b"fake", None).unwrap();
        v.write(&real, b"2");
        assert_eq!(v.read(&v.unlock("b").unwrap()).unwrap(), b"fake");
        assert_eq!(v.read(&v.unlock("a").unwrap()).unwrap(), b"2");
        v.rekey(&real, "c");
        assert!(v.unlock("a").is_err());
        assert_eq!(v.read(&v.unlock("c").unwrap()).unwrap(), b"2");
    }

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn new_vaults_are_format_2() {
        let (v, _) = Vault::create("pass", b"x", KdfParams::insecure_test());
        let b = v.to_bytes();
        assert_eq!(&b[..8], b"FBVAULT2");
        assert_eq!(b[8] & 1, 0, "no legacy slots in a new vault");
    }

    /// Vaults written by v0.6.0 (format 1) still open, and convert on first unlock while
    /// the decoy keeps working.
    #[test]
    fn format_1_vault_migrates_and_keeps_decoy() {
        let v = Vault::from_bytes(&fixture("vault-v1-decoy.fbvault")).unwrap();
        assert_eq!(v.version(), 1);
        assert!(v.unlock("nope").is_err());
        let mut real = v.unlock("old-real-pass").unwrap();
        assert!(real.legacy);
        assert_eq!(v.read(&real).unwrap(), br#"{"which":"real"}"#);
        // Upgrade the open slot and save, as the app does after unlocking.
        let mut v = v;
        v.upgrade(&mut real, "old-real-pass");
        v.write(&real, br#"{"which":"real","v":2}"#);
        let b = v.to_bytes();
        assert_eq!(&b[..8], b"FBVAULT2");
        assert_eq!(b[8] & 1, 1, "the decoy slot may still be old, so keep the legacy parameters");
        let v = Vault::from_bytes(&b).unwrap();
        let r = v.unlock("old-real-pass").unwrap();
        assert!(!r.legacy);
        assert_eq!(v.read(&r).unwrap(), br#"{"which":"real","v":2}"#);
        // The decoy was never re-wrapped, and still opens; then it upgrades too.
        let mut d = v.unlock("old-decoy-pass").unwrap();
        assert!(d.legacy);
        assert_eq!(v.read(&d).unwrap(), br#"{"which":"decoy"}"#);
        let mut v = v;
        v.upgrade(&mut d, "old-decoy-pass");
        v.write(&d, br#"{"which":"decoy","v":2}"#);
        let v = Vault::from_bytes(&v.to_bytes()).unwrap();
        assert_eq!(v.read(&v.unlock("old-decoy-pass").unwrap()).unwrap(), br#"{"which":"decoy","v":2}"#);
        assert_eq!(v.read(&v.unlock("old-real-pass").unwrap()).unwrap(), br#"{"which":"real","v":2}"#);
    }

    #[test]
    fn format_1_without_decoy_drops_legacy_flag() {
        let mut v = Vault::from_bytes(&fixture("vault-v1.fbvault")).unwrap();
        let mut u = v.unlock("old-real-pass").unwrap();
        v.upgrade(&mut u, "old-real-pass");
        v.drop_legacy(&u);
        v.write(&u, b"new");
        let b = v.to_bytes();
        assert_eq!(b[8] & 1, 0);
        let v = Vault::from_bytes(&b).unwrap();
        assert_eq!(v.read(&v.unlock("old-real-pass").unwrap()).unwrap(), b"new");
    }

    #[test]
    fn tampering_is_rejected() {
        let (v, u) = Vault::create("pass", b"hello", KdfParams::insecure_test());
        let good = v.to_bytes();
        let slot_at = 36 + u.slot * SLOT2_LEN;
        let payload_at = HEADER2_LEN + if u.slot == 0 { 4 } else { 4 + v.payloads[0].len() + 4 };
        for i in [slot_at + 3, slot_at + 30, slot_at + SLOT2_LEN - 1] {
            let mut bad = good.clone();
            bad[i] ^= 0x40;
            assert!(Vault::from_bytes(&bad).unwrap().unlock("pass").is_err(), "slot byte {i}");
        }
        for off in [0usize, 30, 5000] {
            let mut bad = good.clone();
            bad[payload_at + off] ^= 0x40;
            let v = Vault::from_bytes(&bad).unwrap();
            let u = v.unlock("pass").unwrap();
            assert!(v.read(&u).is_err(), "payload byte {off}");
        }
        assert!(v.unlock("Pass").is_err(), "wrong passphrase");
        // Absurd KDF parameters are refused instead of hanging.
        let mut bad = good.clone();
        bad[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Vault::from_bytes(&bad).is_err());
        assert!(Vault::from_bytes(b"FBVAULT2 too short").is_err());
    }
}
