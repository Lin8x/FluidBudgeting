# Architecture

```
                ┌──────────────────────── fluidbudgeting-core (Rust) ────────────────────────┐
                │ ledger · CRDT store (HLC, field-level LWW, tombstones, conflicts) · reports │
                │ vault (Argon2id + XChaCha20-Poly1305, real + decoy)  · import/export        │
                │ backups · schedules · SimpleFIN · prices · E2E sync batches                 │
                └───────┬──────────────────┬──────────────────┬──────────────────┬───────────┘
                     WASM (wasm-bindgen)   native            UniFFI             native
                        │                  │                  │                  │
              Web / PWA (Svelte)    Tauri 2 shell       SwiftUI app        server, CLI
              in every browser      desktop + Android   iPhone + iPad
```

## Local first

Each device holds the whole budget in one encrypted file (`vault.fbv`). Nothing readable is
written to disk: the decrypted ledger only exists in memory while unlocked. The apps work with no
network at all.

## Sync

* Every change becomes an operation with a **hybrid logical clock** timestamp (wall time plus a
  counter plus the device id), capped against clock skew.
* Operations go into an **outbox** that survives restarts. When online, the outbox is sealed with
  the household sync key (see docs/crypto.md) and pushed to the server, which keeps a durable SQLite
  queue. Other devices pull and apply.
* Merging is **per field, last writer wins** by HLC, so two devices editing different fields of
  the same transaction both win. Concurrent edits of the *same* field, and an edit racing a delete,
  are kept as **conflicts** the user resolves in the app; nothing is dropped silently.
* Deletes are **tombstones**, so a deleted item can't come back from an old device. A delete-vs-edit
  conflict can be resolved by restoring.

## Vault and decoy

The vault file has two fixed-size slots. Each passphrase is stretched with Argon2id and tried
against both; one opens the real budget, the other (if set) opens the decoy, a generated but
believable budget that refreshes itself daily. Unused slots are random bytes and payloads are
padded to size buckets, so the file looks the same with or without a decoy. Repeated wrong
passphrases slow down exponentially, and an optional wipe-after-N erases the vault.

## Automatic everything

* **Banks:** SimpleFIN Bridge, every 4 hours and on launch. New transactions are categorized by
  vendor rules (moving a vendor updates its past and future payments; a single transaction can
  override).
* **Investments:** prices from Stooq and CoinGecko every hour; only ticker symbols are sent.
* **Net worth:** a snapshot every day; forecasts use each account's growth rate and contribution.
* **Backups:** scheduled per destination with retention (keep last N plus daily, weekly, monthly),
  retry with backoff, and catch-up of missed runs.
* **Updates:** checked daily with per-install jitter; notify by default; stable and beta channels.

## Platforms

| Platform | Shell | Storage | Unlock helpers |
|---|---|---|---|
| Web / PWA | browser | IndexedDB | passkey (WebAuthn PRF) |
| Windows, macOS, Linux | Tauri 2 (system WebView) | app data dir, atomic writes | passkey |
| Android | Tauri 2 + Kotlin plugin | app-private storage | fingerprint (Keystore-wrapped token), `FLAG_SECURE` |
| iPhone, iPad | SwiftUI + UniFFI | `NSFileProtectionComplete` | Face ID / Touch ID (Keychain, `biometryCurrentSet`) |

Desktop windows are native, with no tray icon; closing the window quits the app.

App icons, section tiles, avatars and empty-state art all come from layered SVGs in
[design/icons](../design/icons/README.md). `scripts/icons.sh` exports every size and format for each
platform, so exported files are never edited by hand.

## Layout follows the window

Every platform picks its layout from the window's width and height, never from the device type, and
switches live as the window changes. The breakpoints live in one place per platform and match:
`web/src/lib/layout.svelte.ts` (web, desktop, Android) and `apps/ios/FluidBudgeting/Sources/Layout.swift`.

| Layout | When | Arrangement |
|---|---|---|
| Phone | under 600 wide, or phone-shaped (aspect 0.6 or narrower) up to 840 | bottom bar, one pane, bottom sheets, touch-sized controls |
| Medium | 600 to 839 | side rail, list and detail side by side from 720 |
| Wide | 840 to 1599 | sidebar, two panes |
| Very wide | 1600 and up | sidebar, three panes, more columns, content capped at a readable width |
| Short | under 480 tall and wider than tall | rail, slim headers, side sheets |
| Very short | under 360 tall | also hides the sample-data banner and turns tabs into a menu |

On the web the current layout is written to `<html>` as `data-layout`, `data-nav`, `data-panes`,
`data-w` and `data-h`, so CSS anywhere keys off those instead of its own media queries; `data-kb`
and `--kb` describe the on-screen keyboard. Each layout can do everything the others can. The
approved design is in `mockups/adaptive-layout`, and `pnpm --dir web run layouts` resizes one live
window through every shape and saves screenshots.
