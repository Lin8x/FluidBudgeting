//! Encryption building blocks. Everything here is a thin wrapper around audited RustCrypto
//! crates (`chacha20poly1305`, `aes-gcm`, `argon2`, `hkdf`, `sha2`, `zeroize`, `subtle`);
//! no cryptographic primitive is implemented in this crate.
//!
//! * **XChaCha20-Poly1305** for everything new. Its 192-bit nonces are safe to pick at random.
//! * **AES-256-GCM** only to read data written by older versions (format 1).
//! * **Argon2id** stretches passphrases. Parameters are stored next to the data they protect.
//! * **HKDF-SHA256** derives a separate key for each file or purpose from a master key.
//! * **Envelope**: files and messages that can carry a visible header start with
//!   `"FBX" | version | algorithm | key id`, so algorithms can change later without breaking
//!   old data. (The vault deliberately has no per-payload header; see `vault.rs`.)
//!
//! Format details are documented in `docs/crypto.md`.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub type Key = Zeroizing<[u8; 32]>;

/// A random 32-byte key that's wiped from memory when dropped.
pub fn random_key() -> Key {
    Zeroizing::new(crate::vault::random())
}

/// `nonce(24) | ciphertext | tag(16)`, with `aad` authenticated but not stored.
pub fn xseal(key: &[u8; 32], aad: &[u8], plain: &[u8]) -> Vec<u8> {
    let nonce: [u8; 24] = crate::vault::random();
    let c = XChaCha20Poly1305::new(key.into()).encrypt(XNonce::from_slice(&nonce), Payload { msg: plain, aad }).expect("xchacha20poly1305");
    [nonce.to_vec(), c].concat()
}

pub fn xopen(key: &[u8; 32], aad: &[u8], sealed: &[u8]) -> Option<Vec<u8>> {
    if sealed.len() < 24 + 16 {
        return None;
    }
    XChaCha20Poly1305::new(key.into()).decrypt(XNonce::from_slice(&sealed[..24]), Payload { msg: &sealed[24..], aad }).ok()
}

/// Read format-1 data: `nonce(12) | AES-256-GCM ciphertext | tag(16)`, no AAD.
pub fn legacy_open(key: &[u8; 32], sealed: &[u8]) -> Option<Vec<u8>> {
    use aes_gcm::{Aes256Gcm, Nonce};
    if sealed.len() < 12 + 16 {
        return None;
    }
    Aes256Gcm::new(key.into()).decrypt(Nonce::from_slice(&sealed[..12]), &sealed[12..]).ok()
}

/// Write format-1 data. Kept only for sync, while devices on older versions may still be
/// reading the household's batches (see `sync.rs`).
pub fn legacy_seal(key: &[u8; 32], plain: &[u8]) -> Vec<u8> {
    use aes_gcm::{Aes256Gcm, Nonce};
    let nonce: [u8; 12] = crate::vault::random();
    let c = Aes256Gcm::new(key.into()).encrypt(Nonce::from_slice(&nonce), plain).expect("aes-gcm");
    [nonce.to_vec(), c].concat()
}

/// A key for one purpose, derived from a master key with HKDF-SHA256. Different `info`
/// strings give unrelated keys, so each file gets its own key.
pub fn subkey(master: &[u8; 32], info: &str) -> Key {
    let mut out = Zeroizing::new([0u8; 32]);
    hkdf::Hkdf::<Sha256>::new(None, master).expand(info.as_bytes(), out.as_mut()).expect("hkdf length");
    out
}

/// A short, non-secret fingerprint of a key, stored in headers so a restore can tell
/// "wrong passphrase" from "damaged file" and which key a file needs.
pub fn key_id(key: &[u8; 32]) -> [u8; 8] {
    let k = subkey(key, "fluidbudgeting key id v1");
    Sha256::digest(k.as_ref())[..8].try_into().unwrap()
}

/// Argon2id parameters, stored with whatever they protect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl KdfParams {
    /// 256 MiB of memory, with the pass count tuned to take about a second: two passes in
    /// native apps, one in browsers (WebAssembly runs Argon2 roughly 2 to 3 times slower).
    pub fn current() -> Self {
        if cfg!(test) {
            Self::insecure_test()
        } else if cfg!(target_arch = "wasm32") {
            KdfParams { m_kib: 262_144, t: 1, p: 1 }
        } else {
            KdfParams { m_kib: 262_144, t: 2, p: 1 }
        }
    }
    /// What format-1 vaults and backups used, by platform.
    pub const LEGACY_NATIVE: KdfParams = KdfParams { m_kib: 65_536, t: 3, p: 1 };
    pub const LEGACY_WEB: KdfParams = KdfParams { m_kib: 19_456, t: 2, p: 1 };
    pub fn legacy_for_platform() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::LEGACY_WEB
        } else {
            Self::LEGACY_NATIVE
        }
    }
    /// Fast parameters for tests only.
    pub fn insecure_test() -> Self {
        KdfParams { m_kib: 64, t: 1, p: 1 }
    }
    /// Refuse absurd values from a damaged or hostile header (they'd hang or exhaust memory).
    pub fn sane(&self) -> bool {
        (8..=4 * 1024 * 1024).contains(&self.m_kib) && (1..=64).contains(&self.t) && (1..=16).contains(&self.p) && self.m_kib >= 8 * self.p
    }
    pub fn to_bytes(self) -> [u8; 12] {
        let mut b = [0u8; 12];
        b[..4].copy_from_slice(&self.m_kib.to_le_bytes());
        b[4..8].copy_from_slice(&self.t.to_le_bytes());
        b[8..].copy_from_slice(&self.p.to_le_bytes());
        b
    }
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        let u = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
        Some(KdfParams { m_kib: u(0)?, t: u(4)?, p: u(8)? })
    }
}

/// Stretch a passphrase into a 32-byte key with Argon2id.
pub fn argon2id(pass: &str, salt: &[u8], p: KdfParams) -> Key {
    use argon2::{Algorithm, Argon2, Params, Version};
    let params = Params::new(p.m_kib, p.t, p.p, Some(32)).expect("argon2 params");
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(pass.as_bytes(), salt, out.as_mut()).expect("argon2");
    out
}

/// Compare secrets without leaking where they differ through timing.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    use subtle::ConstantTimeEq;
    a.len() == b.len() && bool::from(a.ct_eq(b))
}

// ---------------------------------------------------------------------------------------
// Envelope
// ---------------------------------------------------------------------------------------

pub const ENVELOPE_MAGIC: &[u8; 3] = b"FBX";
pub const ENVELOPE_VERSION: u8 = 1;
/// Algorithm ids. Only XChaCha20-Poly1305 is written today.
pub const ALG_XCHACHA20POLY1305: u8 = 1;
const ENVELOPE_HEADER: usize = 3 + 1 + 1 + 8;

#[derive(Debug, PartialEq)]
pub enum OpenError {
    /// Not an envelope (maybe older data).
    NotEnvelope,
    /// Written by a newer version with an algorithm we don't know yet.
    Unsupported(u8, u8),
    /// The key's fingerprint doesn't match: wrong key or passphrase.
    WrongKey,
    /// Right key, but the data was changed or damaged.
    Damaged,
}

/// `"FBX" | version | algorithm | key id(8) | nonce(24) | ciphertext | tag`.
/// The header and `context` (e.g. an outer file header) are authenticated.
pub fn seal(key: &[u8; 32], plain: &[u8], context: &[u8]) -> Vec<u8> {
    let mut head = Vec::with_capacity(ENVELOPE_HEADER);
    head.extend_from_slice(ENVELOPE_MAGIC);
    head.push(ENVELOPE_VERSION);
    head.push(ALG_XCHACHA20POLY1305);
    head.extend_from_slice(&key_id(key));
    let aad = [context, &head].concat();
    let body = xseal(key, &aad, plain);
    [head, body].concat()
}

pub fn is_envelope(b: &[u8]) -> bool {
    b.len() >= ENVELOPE_HEADER && &b[..3] == ENVELOPE_MAGIC
}

pub fn open(key: &[u8; 32], b: &[u8], context: &[u8]) -> Result<Vec<u8>, OpenError> {
    if !is_envelope(b) {
        return Err(OpenError::NotEnvelope);
    }
    let (ver, alg) = (b[3], b[4]);
    if ver != ENVELOPE_VERSION || alg != ALG_XCHACHA20POLY1305 {
        return Err(OpenError::Unsupported(ver, alg));
    }
    if !ct_eq(&b[5..13], &key_id(key)) {
        return Err(OpenError::WrongKey);
    }
    let aad = [context, &b[..ENVELOPE_HEADER]].concat();
    xopen(key, &aad, &b[ENVELOPE_HEADER..]).ok_or(OpenError::Damaged)
}

/// The key id stored in an envelope, if it is one.
pub fn envelope_key_id(b: &[u8]) -> Option<[u8; 8]> {
    is_envelope(b).then(|| b[5..13].try_into().unwrap())
}

// ---------------------------------------------------------------------------------------
// Passphrase strength
// ---------------------------------------------------------------------------------------

/// A few hundred of the most used passwords and words, enough to catch the obvious ones.
const COMMON: &[&str] = &[
    "password",
    "passw0rd",
    "123456",
    "1234567",
    "12345678",
    "123456789",
    "1234567890",
    "qwerty",
    "qwertyuiop",
    "asdfgh",
    "asdfghjkl",
    "zxcvbnm",
    "abc123",
    "111111",
    "000000",
    "123123",
    "654321",
    "iloveyou",
    "letmein",
    "welcome",
    "monkey",
    "dragon",
    "football",
    "baseball",
    "basketball",
    "soccer",
    "hockey",
    "master",
    "shadow",
    "sunshine",
    "princess",
    "superman",
    "batman",
    "trustno1",
    "login",
    "admin",
    "administrator",
    "root",
    "secret",
    "freedom",
    "whatever",
    "starwars",
    "pokemon",
    "minecraft",
    "fortnite",
    "hello",
    "charlie",
    "michael",
    "jordan",
    "jennifer",
    "thomas",
    "jessica",
    "ashley",
    "daniel",
    "andrew",
    "joshua",
    "matthew",
    "pepper",
    "ginger",
    "buster",
    "tigger",
    "summer",
    "winter",
    "spring",
    "autumn",
    "flower",
    "cookie",
    "chocolate",
    "banana",
    "orange",
    "purple",
    "yellow",
    "silver",
    "golden",
    "diamond",
    "money",
    "budget",
    "fluidbudgeting",
    "bank",
    "savings",
    "finance",
    "computer",
    "internet",
    "google",
    "facebook",
    "instagram",
    "twitter",
    "apple",
    "samsung",
    "iphone",
    "android",
    "windows",
    "love",
    "family",
    "friends",
    "forever",
    "blessed",
    "jesus",
    "god",
    "angel",
    "heaven",
    "lovely",
    "loveme",
    "babygirl",
    "qazwsx",
    "1qaz2wsx",
    "zaq12wsx",
    "q1w2e3r4",
    "1q2w3e4r",
    "aa123456",
    "password1",
    "password123",
    "welcome1",
    "admin123",
    "correct",
    "horse",
    "battery",
    "staple",
    "changeme",
    "default",
    "guest",
    "test",
    "testing",
    "test123",
    "demo",
    "sample",
];

#[derive(Debug, serde::Serialize, PartialEq)]
pub struct Strength {
    /// 0 (very weak) to 4 (very strong).
    pub score: u8,
    /// Rough guesses needed, as a power of ten.
    pub log10_guesses: f64,
    /// What's wrong, if anything.
    pub warning: String,
    pub suggestion: String,
}

/// Estimate how hard a passphrase is to guess: character variety and length, minus
/// common words, repeats, sequences and keyboard runs.
pub fn strength(pass: &str) -> Strength {
    let lower = pass.to_lowercase();
    let chars: Vec<char> = pass.chars().collect();
    let n = chars.len();
    let mut warning = String::new();
    if n == 0 {
        return Strength { score: 0, log10_guesses: 0.0, warning: "Enter a passphrase.".into(), suggestion: "Use four or more random words.".into() };
    }
    // Alphabet size from the kinds of characters used.
    let mut pool = 0u32;
    if chars.iter().any(|c| c.is_ascii_lowercase()) {
        pool += 26;
    }
    if chars.iter().any(|c| c.is_ascii_uppercase()) {
        pool += 26;
    }
    if chars.iter().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if chars.iter().any(|c| c.is_ascii_punctuation() || *c == ' ') {
        pool += 33;
    }
    if chars.iter().any(|c| !c.is_ascii()) {
        pool += 100;
    }
    // Count "effective" characters: runs, repeats and sequences add little.
    let mut effective = 0.0;
    for i in 0..n {
        let c = chars[i] as i64;
        let repeat = i > 0 && chars[i] == chars[i - 1];
        let seq = i > 0 && ((c - chars[i - 1] as i64).abs() == 1);
        effective += if repeat || seq { 0.25 } else { 1.0 };
    }
    let mut bits = effective * (pool.max(1) as f64).log2();
    // Common words: each one found costs most of its length.
    let letters: String = lower
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'l',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '7' => 't',
            '@' => 'a',
            '$' => 's',
            _ => c,
        })
        .collect();
    let mut found = Vec::new();
    for w in COMMON {
        if w.len() >= 4 && (lower.contains(w) || letters.contains(w)) {
            found.push(*w);
        }
    }
    found.sort_by_key(|w| std::cmp::Reverse(w.len()));
    let covered: usize = found.iter().take(4).map(|w| w.len()).sum::<usize>().min(n);
    if covered > 0 {
        bits -= covered as f64 * (pool.max(1) as f64).log2();
        bits += found.len().min(4) as f64 * 9.0; // ~500 common words to pick from
        if covered * 10 >= n * 8 {
            warning = "This is a very common password.".into();
        } else {
            warning = "It contains a common word or password.".into();
        }
    }
    let unique: std::collections::HashSet<char> = chars.iter().copied().collect();
    if unique.len() <= 2 && n > 2 {
        bits = bits.min(10.0);
        warning = "Repeated characters are easy to guess.".into();
    }
    if lower.chars().all(|c| c.is_ascii_digit()) && warning.is_empty() {
        warning = "Numbers alone are easy to guess.".into();
    }
    let bits = bits.max(1.0);
    let log10_guesses = (bits * std::f64::consts::LOG10_2 * 10.0).round() / 10.0;
    let score = match bits {
        b if b < 28.0 => 0,
        b if b < 40.0 => 1,
        b if b < 56.0 => 2,
        b if b < 72.0 => 3,
        _ => 4,
    };
    if warning.is_empty() && score < 3 {
        warning = if n < 12 { "Short passphrases can be guessed.".into() } else { "This could be guessed with enough tries.".into() };
    }
    let suggestion = if score >= 3 { String::new() } else { "Add more words. Four or more random words you can remember work well.".into() };
    Strength { score, log10_guesses, warning, suggestion }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    /// draft-irtf-cfrg-xchacha-03, appendix A.3.1.
    #[test]
    fn xchacha20poly1305_known_answer() {
        let key: [u8; 32] = hex("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f").try_into().unwrap();
        let nonce = hex("404142434445464748494a4b4c4d4e4f5051525354555657");
        let aad = hex("50515253c0c1c2c3c4c5c6c7");
        let plain = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        let want = hex(concat!(
            "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb",
            "731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b452",
            "2f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff9",
            "21f9664c97637da9768812f615c68b13b52e",
            "c0875924c1c7987947deafd8780acf49"
        ));
        let got = XChaCha20Poly1305::new((&key).into()).encrypt(XNonce::from_slice(&nonce), Payload { msg: plain, aad: &aad }).unwrap();
        assert_eq!(got, want);
        let sealed = [nonce.clone(), want].concat();
        assert_eq!(xopen(&key, &aad, &sealed).unwrap(), plain);
    }

    /// RFC 5869, test case 1.
    #[test]
    fn hkdf_known_answer() {
        let mut okm = [0u8; 42];
        hkdf::Hkdf::<Sha256>::new(Some(&hex("000102030405060708090a0b0c")), &[0x0b; 22]).expand(&hex("f0f1f2f3f4f5f6f7f8f9"), &mut okm).unwrap();
        assert_eq!(okm.to_vec(), hex("3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"));
    }

    /// RFC 9106, section 5.3 (Argon2id).
    #[test]
    fn argon2id_known_answer() {
        use argon2::{Algorithm, Argon2, AssociatedData, ParamsBuilder, Version};
        let params = ParamsBuilder::new().m_cost(32).t_cost(3).p_cost(4).output_len(32).data(AssociatedData::new(&[4u8; 12]).unwrap()).build().unwrap();
        let mut out = [0u8; 32];
        Argon2::new_with_secret(&[3u8; 8], Algorithm::Argon2id, Version::V0x13, params).unwrap().hash_password_into(&[1u8; 32], &[2u8; 16], &mut out).unwrap();
        assert_eq!(out.to_vec(), hex("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659"));
    }

    #[test]
    fn envelope_roundtrip_tamper_and_wrong_key() {
        let k = random_key();
        let sealed = seal(&k, b"secret shop", b"ctx");
        assert!(is_envelope(&sealed));
        assert_eq!(envelope_key_id(&sealed), Some(key_id(&k)));
        assert_eq!(open(&k, &sealed, b"ctx").unwrap(), b"secret shop");
        assert_eq!(open(&random_key(), &sealed, b"ctx"), Err(OpenError::WrongKey));
        assert_eq!(open(&k, &sealed, b"other"), Err(OpenError::Damaged), "context is authenticated");
        for i in [0usize, 4, 13, 20, sealed.len() - 1] {
            let mut bad = sealed.clone();
            bad[i] ^= 1;
            assert!(open(&k, &bad, b"ctx").is_err(), "flipping byte {i} must be caught");
        }
        assert_eq!(open(&k, b"nonsense data here", b""), Err(OpenError::NotEnvelope));
    }

    #[test]
    fn subkeys_differ_and_legacy_reads() {
        let m = random_key();
        assert_ne!(*subkey(&m, "a"), *subkey(&m, "b"));
        assert_eq!(*subkey(&m, "a"), *subkey(&m, "a"));
        let old = legacy_seal(&m, b"old data");
        assert_eq!(legacy_open(&m, &old).unwrap(), b"old data");
        assert!(ct_eq(b"abc", b"abc") && !ct_eq(b"abc", b"abd") && !ct_eq(b"abc", b"ab"));
    }

    #[test]
    fn params_are_checked() {
        assert!(KdfParams { m_kib: 262_144, t: 2, p: 1 }.sane());
        assert!(!KdfParams { m_kib: u32::MAX, t: 2, p: 1 }.sane());
        assert!(!KdfParams { m_kib: 1024, t: 0, p: 1 }.sane());
        let p = KdfParams { m_kib: 262_144, t: 2, p: 1 };
        assert_eq!(KdfParams::from_bytes(&p.to_bytes()), Some(p));
    }

    #[test]
    fn strength_meter() {
        assert_eq!(strength("password").score, 0);
        assert_eq!(strength("123456").score, 0);
        assert!(strength("P@ssw0rd1").score <= 1, "{:?}", strength("P@ssw0rd1"));
        assert!(strength("aaaaaaaaaaaaaaaa").score <= 1);
        assert!(strength("tulip orbit kettle maroon").score >= 3, "{:?}", strength("tulip orbit kettle maroon"));
        assert!(strength("Gx7#qL2!vR9$mWp4").score >= 3);
        assert!(!strength("password").warning.is_empty());
    }
}
