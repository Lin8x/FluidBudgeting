//! End-to-end encrypted sync. The server only ever stores opaque, compressed,
//! encrypted batches of operations; it can't read amounts, payees or account names.
//!
//! Push: `POST /v1/sync/push {device, batches: [{id, data}]}` (data = base64 sealed batch)
//! Pull: `GET  /v1/sync/pull?after=<cursor>` -> `{cursor, batches: [{seq, id, data}]}`

use crate::store::Op;

/// Batches are written in format 1 (AES-256-GCM) for one more release, because devices
/// still on v0.6 or older can only read that, and a batch they can't read is skipped for
/// good. This version already reads format 2 (the XChaCha20-Poly1305 envelope); the next
/// release flips this switch.
pub const WRITE_FORMAT_2: bool = false;
const BATCH_CONTEXT: &[u8] = b"fluidbudgeting sync batch";

/// Encrypt and compress a batch of ops with the household sync key.
pub fn seal_batch(key: &[u8; 32], ops: &[Op]) -> Vec<u8> {
    seal_batch_as(key, ops, WRITE_FORMAT_2)
}

pub fn seal_batch_as(key: &[u8; 32], ops: &[Op], format_2: bool) -> Vec<u8> {
    let z = crate::compress(&serde_json::to_vec(ops).expect("serialize"));
    if format_2 {
        crate::crypto::seal(&crate::crypto::subkey(key, "fluidbudgeting sync v2"), &z, BATCH_CONTEXT)
    } else {
        crate::crypto::legacy_seal(key, &z)
    }
}

pub fn open_batch(key: &[u8; 32], data: &[u8]) -> Result<Vec<Op>, String> {
    let v2 = crate::crypto::is_envelope(data)
        .then(|| crate::crypto::open(&crate::crypto::subkey(key, "fluidbudgeting sync v2"), data, BATCH_CONTEXT).ok())
        .flatten();
    let z = v2.or_else(|| crate::crypto::legacy_open(key, data)).ok_or("A sync batch couldn't be decrypted (wrong sync key?)")?;
    let json = crate::decompress(&z)?;
    serde_json::from_slice(&json).map_err(|e| e.to_string())
}

/// A device link code carries the server URL and the sync key, shown as a QR code on
/// the first device and scanned on the next.
pub fn link_code(server: &str, key: &[u8; 32]) -> String {
    format!("fluidbudgeting:sync?v=1&server={}&key={}", urlenc(server), crate::b64(key).replace('+', "-").replace('/', "_"))
}

pub fn parse_link_code(code: &str) -> Result<(String, [u8; 32]), String> {
    let q = code.trim().strip_prefix("fluidbudgeting:sync?").ok_or("Not a FluidBudgeting link code")?;
    let mut server = None;
    let mut key = None;
    for kv in q.split('&') {
        match kv.split_once('=') {
            Some(("server", v)) => server = Some(urldec(v)),
            Some(("key", v)) => key = crate::unb64(&v.replace('-', "+").replace('_', "/")).ok(),
            _ => {}
        }
    }
    let key: [u8; 32] = key.and_then(|k| k.try_into().ok()).ok_or("Link code has no valid key")?;
    Ok((server.ok_or("Link code has no server")?, key))
}

fn urlenc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~:/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn urldec(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batches_and_codes() {
        let key = crate::vault::random::<32>();
        let mut s = crate::store::Store::new(1);
        let mut m = serde_json::Map::new();
        m.insert("payee".into(), "Secret Shop".into());
        let ops = s.set(1, "txn", "t", &m);
        let sealed = seal_batch(&key, &ops);
        assert!(!sealed.windows(6).any(|w| w == b"Secret"));
        assert_eq!(open_batch(&key, &sealed).unwrap(), ops);
        assert!(open_batch(&crate::vault::random(), &sealed).is_err());
        let v2 = seal_batch_as(&key, &ops, true);
        assert!(crate::crypto::is_envelope(&v2));
        assert_eq!(open_batch(&key, &v2).unwrap(), ops);
        assert!(open_batch(&crate::vault::random(), &v2).is_err());
        let code = link_code("https://budget.example.com:8443/x", &key);
        assert_eq!(parse_link_code(&code).unwrap(), ("https://budget.example.com:8443/x".to_string(), key));
    }
}
