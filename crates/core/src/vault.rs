//! Encrypted vault with two indistinguishable compartments.
//!
//! Layout (all little-endian):
//! ```text
//! "FBVAULT1"                      8   magic
//! m_cost, t_cost, p_cost          12  Argon2id parameters
//! slot[0], slot[1]                2 x 76  salt(16) | nonce(12) | wrapped data key(32+16)
//! payload[0], payload[1]          2 x (len u32 | nonce(12) | AES-256-GCM ciphertext)
//! ```
//! Each passphrase unlocks one slot, and each slot opens its own payload. One slot
//! holds your real data, the other the decoy (or random filler when no decoy is set).
//! Which is which is chosen at random when the vault is created, and the two look
//! identical on disk, so an observer can't tell whether a decoy exists or which
//! compartment a passphrase opened.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};

const MAGIC: &[u8; 8] = b"FBVAULT1";
const SLOT_LEN: usize = 16 + 12 + 48;
const HEADER_LEN: usize = 8 + 12 + 2 * SLOT_LEN;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl KdfParams {
    /// OWASP-recommended Argon2id settings. Native builds use the stronger set.
    pub fn default_for_platform() -> Self {
        if cfg!(target_arch = "wasm32") {
            KdfParams { m_kib: 19_456, t: 2, p: 1 }
        } else {
            KdfParams { m_kib: 65_536, t: 3, p: 1 }
        }
    }
    /// Fast parameters for tests only.
    pub fn insecure_test() -> Self {
        KdfParams { m_kib: 64, t: 1, p: 1 }
    }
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

/// An unlocked compartment: which slot it is and its data key. Platforms may keep this
/// in the OS keychain behind biometrics to allow Face ID / fingerprint unlock.
#[derive(Clone)]
pub struct Unlocked {
    pub slot: usize,
    pub key: [u8; 32],
}

impl Drop for Unlocked {
    fn drop(&mut self) {
        self.key.iter_mut().for_each(|b| *b = 0);
    }
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).expect("system random number generator");
    b
}

fn kek(pass: &str, salt: &[u8], p: KdfParams) -> [u8; 32] {
    let params = Params::new(p.m_kib, p.t, p.p, Some(32)).expect("argon2 params");
    let mut out = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pass.as_bytes(), salt, &mut out)
        .expect("argon2");
    out
}

fn seal(key: &[u8; 32], plain: &[u8]) -> Vec<u8> {
    let nonce: [u8; 12] = random();
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key)).encrypt(Nonce::from_slice(&nonce), plain).expect("aes-gcm");
    [nonce.to_vec(), c].concat()
}

fn open(key: &[u8; 32], sealed: &[u8]) -> Option<Vec<u8>> {
    if sealed.len() < 12 {
        return None;
    }
    Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key)).decrypt(Nonce::from_slice(&sealed[..12]), &sealed[12..]).ok()
}

fn make_slot(pass: &str, data_key: &[u8; 32], p: KdfParams) -> Vec<u8> {
    let salt: [u8; 16] = random();
    let k = kek(pass, &salt, p);
    [salt.to_vec(), seal(&k, data_key)].concat()
}

fn filler_slot() -> Vec<u8> {
    let mut v = vec![0u8; SLOT_LEN];
    getrandom::getrandom(&mut v).expect("rng");
    v
}

/// Compress, then pad: `len u32 | zstd | random padding`.
fn pack(plain: &[u8], min_len: usize) -> Vec<u8> {
    let z = crate::compress(plain);
    let body = 4 + z.len();
    let target = bucket(body.max(min_len));
    let mut out = Vec::with_capacity(target);
    out.extend_from_slice(&(z.len() as u32).to_le_bytes());
    out.extend_from_slice(&z);
    let mut pad = vec![0u8; target - body];
    getrandom::getrandom(&mut pad).expect("rng");
    out.extend_from_slice(&pad);
    out
}

fn unpack(b: &[u8]) -> Option<Vec<u8>> {
    let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    crate::decompress(b.get(4..4 + n)?).ok()
}

pub struct Vault {
    pub params: KdfParams,
    slots: [Vec<u8>; 2],
    payloads: [Vec<u8>; 2],
}

impl Vault {
    /// New vault holding `data` under `pass`. The other compartment is random filler.
    pub fn create(pass: &str, data: &[u8], params: KdfParams) -> (Vault, Unlocked) {
        let slot = (random::<1>()[0] & 1) as usize;
        let key: [u8; 32] = random();
        let mut v = Vault { params, slots: [filler_slot(), filler_slot()], payloads: [Vec::new(), Vec::new()] };
        v.slots[slot] = make_slot(pass, &key, params);
        let sealed = seal(&key, &pack(data, 0));
        let mut filler = vec![0u8; sealed.len()];
        getrandom::getrandom(&mut filler).expect("rng");
        v.payloads[slot] = sealed;
        v.payloads[1 - slot] = filler;
        (v, Unlocked { slot, key })
    }

    pub fn from_bytes(b: &[u8]) -> Result<Vault, VaultError> {
        if b.len() < HEADER_LEN || &b[..8] != MAGIC {
            return Err(VaultError::BadFormat);
        }
        let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let params = KdfParams { m_kib: u(8), t: u(12), p: u(16) };
        let s0 = b[20..20 + SLOT_LEN].to_vec();
        let s1 = b[20 + SLOT_LEN..HEADER_LEN].to_vec();
        let mut at = HEADER_LEN;
        let mut payloads = [Vec::new(), Vec::new()];
        for p in payloads.iter_mut() {
            let n = u32::from_le_bytes(b.get(at..at + 4).ok_or(VaultError::BadFormat)?.try_into().unwrap()) as usize;
            *p = b.get(at + 4..at + 4 + n).ok_or(VaultError::BadFormat)?.to_vec();
            at += 4 + n;
        }
        Ok(Vault { params, slots: [s0, s1], payloads })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        for x in [self.params.m_kib, self.params.t, self.params.p] {
            out.extend_from_slice(&x.to_le_bytes());
        }
        out.extend_from_slice(&self.slots[0]);
        out.extend_from_slice(&self.slots[1]);
        for p in &self.payloads {
            out.extend_from_slice(&(p.len() as u32).to_le_bytes());
            out.extend_from_slice(p);
        }
        out
    }

    /// Try the passphrase against both slots. Both are always tried, so timing does not
    /// reveal which compartment opened.
    pub fn unlock(&self, pass: &str) -> Result<Unlocked, VaultError> {
        let mut found = None;
        for (i, s) in self.slots.iter().enumerate() {
            let k = kek(pass, &s[..16], self.params);
            if let Some(dk) = open(&k, &s[16..]) {
                if found.is_none() && dk.len() == 32 {
                    found = Some(Unlocked { slot: i, key: dk.try_into().unwrap() });
                }
            }
        }
        found.ok_or(VaultError::WrongPassphrase)
    }

    pub fn read(&self, u: &Unlocked) -> Result<Vec<u8>, VaultError> {
        open(&u.key, &self.payloads[u.slot]).and_then(|p| unpack(&p)).ok_or(VaultError::WrongPassphrase)
    }

    /// Re-encrypt one compartment. The other compartment's bytes are left untouched
    /// (it can't be told apart from filler, so it can't be resized safely).
    pub fn write(&mut self, u: &Unlocked, data: &[u8]) {
        self.payloads[u.slot] = seal(&u.key, &pack(data, 0));
    }

    /// Change the passphrase of the compartment that's open.
    pub fn rekey(&mut self, u: &Unlocked, new_pass: &str) {
        self.slots[u.slot] = make_slot(new_pass, &u.key, self.params);
    }

    /// Set (or replace) the decoy: the other compartment gets `decoy_pass` and `decoy_data`.
    /// Returns an error if the decoy passphrase is the same as the real one.
    pub fn set_decoy(&mut self, real: &Unlocked, decoy_pass: &str, decoy_data: &[u8]) -> Result<Unlocked, VaultError> {
        let k = kek(decoy_pass, &self.slots[real.slot][..16], self.params);
        if open(&k, &self.slots[real.slot][16..]).is_some() {
            return Err(VaultError::Crypto);
        }
        let other = 1 - real.slot;
        let key: [u8; 32] = random();
        self.slots[other] = make_slot(decoy_pass, &key, self.params);
        let d = Unlocked { slot: other, key };
        self.payloads[other] = seal(&d.key, &pack(decoy_data, self.payloads[real.slot].len().saturating_sub(28)));
        Ok(d)
    }

    /// Remove the decoy, replacing it with filler. Only possible from the real compartment.
    pub fn clear_decoy(&mut self, real: &Unlocked) {
        let other = 1 - real.slot;
        self.slots[other] = filler_slot();
        let mut f = vec![0u8; self.payloads[real.slot].len()];
        getrandom::getrandom(&mut f).expect("rng");
        self.payloads[other] = f;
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
        let d = v.set_decoy(&real, "decoy-pass", b"fake data").unwrap();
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
            let mut c = Vault { params: self.params, slots: self.slots.clone(), payloads: self.payloads.clone() };
            c.set_decoy(real, "real-pass", b"x").is_err()
        }
    }

    #[test]
    fn writing_real_keeps_decoy() {
        let p = KdfParams::insecure_test();
        let (mut v, real) = Vault::create("a", b"1", p);
        v.set_decoy(&real, "b", b"fake").unwrap();
        v.write(&real, b"2");
        assert_eq!(v.read(&v.unlock("b").unwrap()).unwrap(), b"fake");
        assert_eq!(v.read(&v.unlock("a").unwrap()).unwrap(), b"2");
        v.rekey(&real, "c");
        assert!(v.unlock("a").is_err());
        assert_eq!(v.read(&v.unlock("c").unwrap()).unwrap(), b"2");
    }
}
