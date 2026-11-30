# Security policy

## Reporting a vulnerability

Please report privately, never in a public issue:

* **GitHub:** [Report a vulnerability](https://github.com/Lin8x/FluidBudgeting/security/advisories/new) (preferred), or
* **Email:** lin8x.github@gmail.com. Encrypt with the release key if you like
  (fingerprint `2D11 6D85 99BE B88E 4362 DDCF 90E9 B8EB 0433 1FA9`, [docs/release-key.asc](docs/release-key.asc)).

Include what you found, how to reproduce it, and the version (Settings > About > Copy diagnostics).
You'll get a reply within 7 days. Fixes for serious issues ship as soon as they're ready, with a
GitHub security advisory and credit if you want it.

## Supported versions

Only the latest stable release gets security fixes. Update from Settings > Updates.

## Scope

In scope: the apps, the server, the core library, release signing, install scripts and the
published images and packages. Especially interesting: anything that reveals vault contents
without the passphrase, distinguishes a decoy vault from a real one, lets the sync server read or
alter data undetected, bypasses update verification, or lets one device act after being revoked.

Out of scope: attacks needing an already-unlocked device in the attacker's hands, SimpleFIN's own
service, and denial of service against a self-hosted server you don't own.

## How releases are protected

See [docs/verify.md](docs/verify.md): GPG-signed `SHA256SUMS`, minisign-signed desktop updates, a
pinned Android certificate, cosign-signed images, SBOMs and build provenance. Signing keys exist
only as GitHub Actions secrets and in an encrypted offline backup.
