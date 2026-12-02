# Encryption in FluidBudgeting

This page describes how FluidBudgeting encrypts your data, the file formats, and where each
part of the project's encryption requirements stands. It is written for reviewers.

> **Not audited.** These designs use audited, widely used libraries, but FluidBudgeting
> itself has **not** had a third-party cryptography review yet. Nothing here should be
> described as "audited" until one has been done and published.

## Libraries

All cryptography comes from the RustCrypto project, used through the shared Rust core
(`crates/core`), so every platform (desktop, Android, iPhone, web, server) runs the same code:

| Purpose | Crate |
|---|---|
| Authenticated encryption | `chacha20poly1305` (XChaCha20-Poly1305), `aes-gcm` (reading old data only) |
| Passphrase stretching | `argon2` (Argon2id, RFC 9106) |
| Key derivation | `hkdf` + `sha2` (HKDF-SHA256, RFC 5869) |
| Wiping keys, constant-time compares | `zeroize`, `subtle` |
| Randomness | `getrandom` (the operating system's generator; `crypto.getRandomValues` in browsers) |

No cryptographic primitive is implemented in this repository. The wrappers are in
[`crates/core/src/crypto.rs`](../crates/core/src/crypto.rs).

## Keys

```text
passphrase ──Argon2id(salt, 256 MiB)──▶ key-encryption key ──wraps──▶ master key (random, per compartment)
                                                                          │
                                                       HKDF-SHA256("fluidbudgeting vault payload v2")
                                                                          ▼
                                                                    vault data key
```

* The **master key** never encrypts data directly. Each file or purpose gets its own key
  derived from it with HKDF and a distinct label.
* **Biometric unlock** keeps the master key (never the passphrase) behind the device's secure
  hardware: in the iOS Keychain with Face ID/Touch ID, in the Android Keystore behind a
  biometric prompt, and on desktop and the web encrypted with a key from a passkey (WebAuthn
  PRF), so Windows Hello, Touch ID or a security key must approve each unlock.
* **Backups** are encrypted with a key stretched from a separate backup passphrase, so a
  backup can be restored on a new device.
* **Sync** uses a random 256-bit household key, handed from device to device as a QR code.
  The server never sees it.

Argon2id settings: 256 MiB of memory, 2 passes in the native apps and 1 in browsers, about a
second on a typical device. The settings are stored with the data, so they can be raised later
without breaking existing files. The vault tries both of its slots in parallel (in native apps)
so unlocking costs one key stretch.

## Formats

Every format has a version number. New algorithms get new ids, and old data stays readable.

### Envelope (`"FBX"`)

Used where a visible header is fine (backups, and sync batches from the next release):

```text
"FBX" | version (1) | algorithm (1 = XChaCha20-Poly1305) | key id [8] | nonce [24] | ciphertext | tag [16]
```

The header, and the outer file header around it, are authenticated as associated data. The key
id is the first 8 bytes of `SHA-256(HKDF(key, "fluidbudgeting key id v1"))`: it reveals nothing
about the key, but lets the app say "wrong passphrase" instead of "damaged file".

### Vault (`"FBVAULT2"`)

```text
"FBVAULT2" | flags u8 | reserved [3] | Argon2id m,t,p | legacy m,t,p
slot[0], slot[1]:       salt [16] | nonce [24] | XChaCha20-Poly1305(master key)        (88 bytes each)
payload[0], payload[1]: len u32 | nonce [24] | XChaCha20-Poly1305(len | zstd(data) | random padding)
```

The vault has two compartments (your data, and a decoy or random filler) that must look
identical on disk. That's why its payloads carry **no** per-payload header: a header on one
payload and not the other would show which is filler. The file's version covers both.

### Backup (`"FBBACKUP"`, format 2)

```text
"FBBACKUP" | version u16 = 2 | flags u16 (bit 0 = encrypted)
encrypted: kdf u8 (1 = Argon2id) | m u32 | t u32 | p u32 | salt [16] | envelope
plain:     zstd(JSON)
```

Backups are **encrypted by default**. A plain backup is only made when encryption is turned off
in Settings → Backups, which shows a warning while it's off. People who were already backing up
without a passphrase before this change keep working, with the switch shown as off.

### Sync batches

Format 1 (`nonce [12] | AES-256-GCM`) is still **written** for one release, because devices on
v0.6 or older can only read that, and a batch they can't read is skipped for good. This version
already **reads** format 2 (an envelope keyed with `HKDF(sync key, "fluidbudgeting sync v2")`).
The next release switches writing to format 2 (`sync::WRITE_FORMAT_2`).

## Old data

* **Vault format 1** (`"FBVAULT1"`, AES-256-GCM, 64 MiB Argon2id) is still read. On the first
  unlock the file becomes format 2: the slot that opened is re-wrapped with the passphrase just
  typed, and the payload is re-encrypted on the next save. The *other* slot can't be re-wrapped
  without its own passphrase, so it's kept as it was (padded to the new size) and the header keeps
  the old Argon2id settings until it is. If you have no decoy, that marker is dropped right away.
  A decoy upgrades the first time its passphrase is used.
* **Backup format 1** is still restored. It didn't record its Argon2id settings, so both the
  native and browser settings are tried.
* Tests restore real files written by v0.6.0 (`crates/core/tests/fixtures/`).

## Passphrases

A strength meter (`pass_strength`) rates new passphrases on the lock screen, when changing the
passphrase, for the decoy and for backups. It checks length, character variety, common
passwords and words (including l33t spellings), repeats and sequences, and suggests using four or
more random words.

## Hygiene

* Keys are held in `Zeroizing` buffers and the unlocked master key is wiped when locking.
  Browsers and garbage-collected UI layers can't guarantee wiping, and decrypted budget data lives
  in memory while unlocked. It's dropped on lock.
* Key ids are compared in constant time, and device tokens are looked up by their SHA-256 hash on
  the server.
* No keys, passphrases or decrypted data go to logs. There is no telemetry or crash reporting.

## Tests

* Known-answer tests for XChaCha20-Poly1305 (draft-irtf-cfrg-xchacha-03, A.3.1), HKDF-SHA256
  (RFC 5869, case 1) and Argon2id (RFC 9106, section 5.3).
* Changed bytes in vault slots, payloads, backup headers and bodies, and envelopes are rejected.
* Wrong passphrases are rejected.
* Vaults and backups written by v0.6.0 still open, and a format-1 vault with a decoy converts
  without losing either compartment.

## Status against the requirements

| Requirement | Status |
|---|---|
| Audited libraries only, no custom crypto | ✅ RustCrypto crates throughout |
| Data at rest with XChaCha20-Poly1305 or AES-256-GCM-SIV | ✅ Vault and backups use XChaCha20-Poly1305. Sync batches switch next release (see above) |
| A separate key per file or database | ✅ HKDF subkeys per purpose from each master key |
| Master key wraps data keys | ✅ |
| Master key in secure hardware | 🟡 Biometric unlock keeps the master key in the Keychain/Keystore/Windows Hello. Making hardware the *default* holder (with the passphrase optional) changes how unlock and decoys work, and is planned as its own change |
| Argon2id ≥ 256 MiB, ~1 s, random salt | ✅ |
| Strength meter | ✅ |
| Backups encrypted by default, with an off switch | ✅ |
| Documented format, key id and version header | ✅ This page |
| Hybrid post-quantum device keys (X25519 + ML-KEM-768) | 🟡 Today devices share a symmetric 256-bit key by QR code, with no public-key exchange, so there is nothing for a quantum computer to break in transit. A public-key exchange is needed for key rotation (below), and will be X25519 + ML-KEM-768 once a RustCrypto ML-KEM release has had an independent review (`ml-kem` is currently pre-1.0 and unaudited) |
| Hybrid post-quantum signatures (Ed25519 + ML-DSA) | ⏳ Same reason: no reviewed Rust ML-DSA yet |
| TLS 1.3 only, hybrid PQ key exchange | 🟡 The proxy configs in `deploy/proxy/` now allow TLS 1.3 only and prefer X25519MLKEM768 (Caddy 2.10+, nginx with OpenSSL 3.5+, Traefik 3.4+). The apps' own HTTP client uses rustls with the *ring* provider, which has no ML-KEM. Switching to the *aws-lc-rs* provider adds a C/CMake build to the Android and Windows builds, so it's a separate change. Requests to banks, price and news services keep TLS 1.2 as a minimum, because some of them don't offer 1.3 |
| End-to-end encrypted sync | ✅ The server stores only ciphertext |
| Revoke linked devices | ✅ |
| Rotate keys when a device is removed | ⏳ Needs the public-key exchange above, to hand the new key to the remaining devices |
| Algorithm and version header on every encrypted file and message | ✅ Except vault payloads, by design (deniability). The vault header carries the version |
| Release signing with Ed25519 GPG | ✅ |
| Post-quantum release signatures alongside | ⏳ Blocked on tooling: GnuPG's stable releases don't sign with ML-DSA yet, and minisign has no PQ successor in wide use. To be added when they do |
| Wipe keys, constant-time compares, nothing secret in logs | ✅ With the limits noted above |
| Known-answer, tamper, wrong-passphrase and old-version tests | ✅ |
| Third-party review before saying "audited" | ⏳ Not done yet |
| Keep reading old data, migrate on next write | ✅ |
