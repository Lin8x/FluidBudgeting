<div align="center">

<img src="docs/images/logo.png" alt="FluidBudgeting logo" width="112" height="112">

# FluidBudgeting

**Private, automatic budgeting for every device you own.**

Spending, budgets, investments, net worth and forecasts that update on their own,
encrypted on your device and hidden until you unlock it.

[![CI](https://github.com/Lin8x/FluidBudgeting/actions/workflows/ci.yml/badge.svg)](https://github.com/Lin8x/FluidBudgeting/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Lin8x/FluidBudgeting?sort=semver)](https://github.com/Lin8x/FluidBudgeting/releases/latest)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Docker](https://img.shields.io/badge/ghcr.io-lin8x%2Ffluidbudgeting-2496ED?logo=docker&logoColor=white)](https://github.com/Lin8x/FluidBudgeting/pkgs/container/fluidbudgeting)
[![Signed releases](https://img.shields.io/badge/releases-GPG%20signed-success)](docs/verify.md)
[![No telemetry](https://img.shields.io/badge/telemetry-none-success)](#privacy-and-security)

[**Download**](#install) · [Open the web app](https://lin8x.github.io/FluidBudgeting/) · [Self-host](docs/self-hosting.md) · [Verify a download](docs/verify.md)

<a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64-setup.exe"><img alt="Windows" src="https://img.shields.io/badge/Windows-download-0078D4?style=for-the-badge&logo=windows&logoColor=white"></a>
<a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-macos-universal.dmg"><img alt="macOS" src="https://img.shields.io/badge/macOS-download-000000?style=for-the-badge&logo=apple&logoColor=white"></a>
<a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.AppImage"><img alt="Linux" src="https://img.shields.io/badge/Linux-AppImage-FCC624?style=for-the-badge&logo=linux&logoColor=black"></a>
<a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting.apk"><img alt="Android" src="https://img.shields.io/badge/Android-APK-3DDC84?style=for-the-badge&logo=android&logoColor=white"></a>
<a href="#iphone-and-ipad"><img alt="iOS" src="https://img.shields.io/badge/iOS-AltStore%20%7C%20Xcode-147EFB?style=for-the-badge&logo=apple&logoColor=white"></a>
<a href="https://lin8x.github.io/FluidBudgeting/"><img alt="Web app" src="https://img.shields.io/badge/Web-open%20app-5A0FC8?style=for-the-badge&logo=pwa&logoColor=white"></a>

<img src="docs/images/screenshot-overview.png" alt="FluidBudgeting overview with net worth, monthly spending and budgets (sample data)" width="860">

<sub>Screenshots use made-up sample data.</sub>

</div>

## Contents

- [Features](#features)
- [Is it really automatic?](#is-it-really-automatic)
- [Install](#install)
  - [Windows](#windows) · [macOS](#macos) · [Linux](#linux) · [Android](#android) · [iPhone and iPad](#iphone-and-ipad) · [Web](#web-app-pwa) · [Server (Docker)](#server-docker)
- [Updates](#updates)
- [Privacy and security](#privacy-and-security)
- [Backups](#backups)
- [Sync between devices](#sync-between-devices)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Building from source](#building-from-source)
- [Project layout](#project-layout)
- [FAQ](#faq)
- [Contributing](#contributing) · [Security](#reporting-a-vulnerability) · [License](#license)

## Features

**See where the money goes**
- Biggest payments, spending by category and by vendor, month over month.
- Move a vendor to another category once: it applies to its past and future payments. Override a single payment when you need to.
- Budgets per category with rollover, pace ("ahead of pace") and over-budget alerts.
- Recurring payments and subscriptions found for you, with their yearly cost.

**Know what you're worth**
- Net worth across cash, cards, loans, investments, property and vehicles, recorded every day.
- Investments with live prices, cost basis and gains.
- Predicted assets: 5 to 40 year forecasts with conservative, expected and optimistic lines, using each account's growth rate and monthly contribution.
- Multiple currencies, with your main currency for totals.

**Jump to your bank**
- One tap opens your bank's or broker's app (or website) from any account. Presets for common banks; add your own.

**Everywhere**
- Windows, macOS, Linux, Android, iPhone, iPad and any browser. Native windows on desktop (no tray icon; closing the window quits).
- Light and dark themes, keyboard shortcuts, notifications, WCAG AA contrast, works offline.

<p align="center">
<img src="docs/images/screenshot-spending.png" alt="Spending by category (sample data)" width="620">
<img src="docs/images/screenshot-mobile.png" alt="Phone layout (sample data)" width="200">
</p>

## Is it really automatic?

Yes, once it's connected:

| What | How it stays current | You do |
|---|---|---|
| Bank and card transactions | [SimpleFIN Bridge](https://beta-bridge.simplefin.org/), every 4 hours | Connect once (paste a setup token) |
| Balances | Same sync | Nothing |
| Categories | Vendor rules learned from your changes | Fix a vendor once |
| Investment prices | Stooq and CoinGecko, every hour | Add holdings once (or let SimpleFIN bring them) |
| Net worth history | Daily snapshot | Nothing |
| Property and vehicles | Yearly growth or depreciation rate | Set the rate once |
| Backups | On your schedule, with retention | Pick a destination |
| Your other devices | End-to-end encrypted sync | Scan a QR code once |

SimpleFIN Bridge is a small paid service (about $15 a year) that gives read-only access to most US
and Canadian banks. It can't move money. If you'd rather not use it, import CSV, OFX, QFX or QIF
files from any bank; the app remembers each bank's format.

> **Privacy note:** bank sync talks to SimpleFIN directly from your device (or through your own
> server for the web app). Price updates send only ticker symbols. Nothing else leaves your device
> unless you turn on sync or backups, and those are encrypted first.

## Install

Every download is listed in a GPG-signed `SHA256SUMS`. See [docs/verify.md](docs/verify.md).

### Windows

| Method | Command or file |
|---|---|
| Installer | [`FluidBudgeting-windows-x64-setup.exe`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64-setup.exe) (per-user, no admin) |
| MSI | [`FluidBudgeting-windows-x64.msi`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64.msi) (for IT deployment) |
| Portable | [`FluidBudgeting-windows-x64-portable.zip`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64-portable.zip) (updates itself in place) |
| winget | `winget install Lin8x.FluidBudgeting` |
| Scoop | `scoop bucket add lin8x https://github.com/Lin8x/FluidBudgeting` then `scoop install fluidbudgeting` |
| Chocolatey | `choco install fluidbudgeting` |
| Script | `irm https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.ps1 \| iex` |

> **SmartScreen:** FluidBudgeting isn't code-signed with a paid certificate yet, so Windows may
> show "Windows protected your PC" the first time. Click **More info**, then **Run anyway**. Check
> the file against `SHA256SUMS` first if you want to be sure it's genuine.

### macOS

| Method | Command or file |
|---|---|
| Disk image | [`FluidBudgeting-macos-universal.dmg`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-macos-universal.dmg) (Apple silicon and Intel, macOS 11+) |
| Homebrew | `brew install --cask lin8x/tap/fluidbudgeting` |
| Script | `curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.sh \| sh` |

> **Gatekeeper:** the app isn't notarized yet (that needs a paid Apple Developer account), so
> macOS says it "can't be opened because Apple cannot check it". Right-click the app, choose
> **Open**, then **Open** again. On macOS 15 and later: open it once, then go to **System Settings >
> Privacy & Security** and click **Open Anyway**. Homebrew and the install script do this for you.

### Linux

| Method | Command or file |
|---|---|
| AppImage | [`FluidBudgeting-linux-x86_64.AppImage`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.AppImage) · [`aarch64`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-aarch64.AppImage) (updates itself) |
| Debian, Ubuntu | [`FluidBudgeting-linux-amd64.deb`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-amd64.deb) · [`arm64`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-arm64.deb) |
| Fedora, openSUSE | [`FluidBudgeting-linux-x86_64.rpm`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.rpm), or `sudo dnf copr enable lin8x/fluidbudgeting && sudo dnf install fluidbudgeting`, or the OBS repository |
| Arch | `yay -S fluidbudgeting-bin` (AUR) |
| Flatpak | `flatpak install flathub io.github.lin8x.fluidbudgeting` |
| Snap | `sudo snap install fluidbudgeting` |
| Nix | `nix run github:Lin8x/FluidBudgeting` |
| Tarball | [`FluidBudgeting-linux-x86_64.tar.gz`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.tar.gz) |
| Script | `curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.sh \| sh` (per-user, verifies GPG and SHA-256, `--uninstall` to remove) |

Flathub, Snap Store, AUR, COPR and the other stores publish shortly after each release.

### Android

| Method | Link |
|---|---|
| APK | [`FluidBudgeting.apk`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting.apk) (Android 8+, updates itself) |
| Obtainium | [Add to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/Lin8x/FluidBudgeting) |
| F-Droid | `io.github.lin8x.fluidbudgeting` (after inclusion; built and signed by F-Droid) |
| Google Play | Coming soon |

### iPhone and iPad

| Method | How |
|---|---|
| AltStore / SideStore | Add the source `https://lin8x.github.io/FluidBudgeting/altstore.json`, then install. Updates appear in AltStore. |
| Your own Apple ID (Xcode) | Download [`FluidBudgeting-iOS-Xcode.zip`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-iOS-Xcode.zip), fill in two lines in `Signing.xcconfig`, press Run. Steps in [BUILD-iOS.md](apps/ios/BUILD-iOS.md). |
| Unsigned IPA | [`FluidBudgeting.ipa`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting.ipa) for other sideloading tools |
| Home Screen web app | Open the [web app](https://lin8x.github.io/FluidBudgeting/) in Safari, **Share > Add to Home Screen** |
| TestFlight / App Store | Coming soon |

The iOS app is native SwiftUI with Face ID, built on the same Rust core as every other version.
Apple limits background work: banks and prices refresh whenever you open the app, and in the
background only while the vault is still unlocked.

### Web app (PWA)

Open **https://lin8x.github.io/FluidBudgeting/** in any modern browser and install it from the
address bar. It runs fully in your browser; your data stays in that browser's storage, encrypted.
For bank sync from the web app you need your own [server](#server-docker) (browsers can't reach
SimpleFIN directly).

### Server (Docker)

```sh
curl -fsSLO https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/compose.yaml
docker compose up -d   # then open http://localhost:8080
```

Images: `ghcr.io/lin8x/fluidbudgeting` (amd64 and arm64, distroless, signed with cosign).
Templates for **Portainer, Unraid, TrueNAS and CasaOS** are in [`deploy/`](deploy), and reverse
proxy examples (Caddy, nginx, Traefik, with optional SSO) in [`deploy/proxy`](deploy/proxy).
Full guide: [docs/self-hosting.md](docs/self-hosting.md).

## Updates

The app checks for updates once a day (at a slightly different time on each install), tells you,
and installs when you say so. Change it in **Settings > Updates**: daily, weekly or only when you
ask; notify or download automatically; stable or beta channel.

| Installed with | How it updates |
|---|---|
| Installer, DMG, AppImage, .deb, .rpm, portable zip, install scripts | In the app, after checking the signature |
| Homebrew, winget, Scoop, Chocolatey, Snap, Flatpak, AUR, COPR, OBS | The app runs that package manager's update command |
| Nix | Your flake or `nix profile upgrade` |
| APK, Obtainium | In the app (Android asks to confirm), or Obtainium |
| F-Droid, Play | That store |
| AltStore / SideStore | AltStore |
| Xcode build | Download the new zip and press Run |
| Web app | Reloads to the new version when you click **Update** |
| Docker | `docker compose pull`, Watchtower, or the in-app button (opt-in) |

Before an update installs, a copy of your encrypted vault is saved (in a `pre-update` folder next to it), so you can go back to the previous version if you need to.

## Privacy and security

- **Hidden until unlocked.** Nothing shows, not even account names, before you enter your passphrase or use Face ID, Touch ID, fingerprint or a passkey.
- **Encrypted at rest** with Argon2id and AES-256-GCM. Readable data only exists in memory while unlocked.
- **Decoy mode.** A second passphrase opens a believable fake budget with different accounts and values. From the outside nobody can tell a decoy exists.
- **Auto-lock** after inactivity and when the app goes to the background; **privacy screen** in the app switcher and during screen recording; **hide amounts** with one click (`Ctrl/⌘ Shift H`).
- **Brute-force protection:** wrong passphrases slow down exponentially; optional erase after 5, 10 or 20 tries.
- **End-to-end encrypted sync:** your server stores sealed blobs it can't read. Revoke a lost device instantly.
- **No account, no telemetry, no ads, no trackers.** **Copy diagnostics** gives you counts and versions only, to paste into an issue yourself.
- **Signed releases:** GPG-signed checksums, minisign-signed updates, a pinned APK certificate, cosign-signed Docker images, SBOMs and build provenance. See [docs/verify.md](docs/verify.md).

## Backups

**Settings > Backups** sends compressed, optionally encrypted `.fbbackup` files on a schedule
(hourly, daily, weekly, monthly or cron) with retention (keep last N, plus daily, weekly and
monthly). Missed runs catch up the next time the app opens, and failures retry with backoff.

| Destination | From the apps | Through your server (rclone) |
|---|---|---|
| S3, Backblaze B2, Cloudflare R2, Wasabi, MinIO | ✓ | ✓ |
| WebDAV, Nextcloud | ✓ | ✓ |
| HTTP(S) PUT/POST | ✓ | |
| iCloud Drive / Files folder (iOS) | ✓ | |
| SFTP, FTP/FTPS, SMB | | ✓ |
| Google Drive, OneDrive, Dropbox | | ✓ |

**Test connection** writes and deletes a small file. **Restore** shows what's in a backup before replacing anything.

## Sync between devices

1. Run the [server](#server-docker) behind HTTPS.
2. On your first device: **Settings > Sync**, enter the server address.
3. On each other device: **Join** with the QR code or link code from the first.

Edits made offline sync when you're back online. If two devices change the same thing, the app
shows both versions and lets you choose.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl/⌘ 1` to `9` | Go to Overview, Spending, Transactions, Budgets, Accounts, Investments, Forecast, Bank apps, Settings |
| `Ctrl/⌘ L` | Lock now |
| `Ctrl/⌘ Shift H` | Hide or show amounts |
| `Ctrl/⌘ R` | Sync now |
| `Ctrl/⌘ ,` | Settings |

## Building from source

Needs Rust (stable), Node.js 22 with pnpm, and for desktop the platform's WebView libraries.

```sh
git clone https://github.com/Lin8x/FluidBudgeting && cd FluidBudgeting
scripts/setup.sh          # toolchains and dependencies (--android, --ios for mobile)
scripts/doctor.sh         # checks what's installed and how to fix what's missing
scripts/dev.sh            # web app with live reload (also: desktop, server, android, ios)
scripts/test.sh           # all tests (--e2e for the browser test)
scripts/build.sh desktop  # or web, server, android, ios, docker, all
```

Other scripts: `lint.sh`, `format.sh`, `verify.sh`, `release.sh`, `clean.sh`. Releases use
[Conventional Commits](https://www.conventionalcommits.org) and [git-cliff](https://git-cliff.org).

There's also a command line tool for scripting: `fluidbudgeting-cli overview`,
`fluidbudgeting-cli export-csv`, and more in [docs/api.md](docs/api.md).

## Project layout

| Path | What's there |
|---|---|
| `crates/core` | The shared Rust core: ledger, sync, reports, vault, decoy, import, backups |
| `crates/wasm`, `crates/ffi`, `crates/cli` | Bindings for the web app (WASM), iOS (UniFFI) and the CLI |
| `web` | The app UI (Svelte 5), used by the web, desktop and Android builds |
| `apps/desktop` | Tauri 2 shell for Windows, macOS, Linux and Android |
| `apps/ios` | Native SwiftUI app |
| `server` | Optional sync and relay server |
| `deploy`, `packaging`, `fastlane` | Docker templates, store manifests, F-Droid metadata |
| `docs` | [Architecture](docs/architecture.md), [self-hosting](docs/self-hosting.md), [API and CLI](docs/api.md), [verification](docs/verify.md) |

## FAQ

**Can FluidBudgeting move my money?** No. SimpleFIN access is read-only and the app has no payment features.

**What if I forget my passphrase?** It can't be recovered; that's what makes the encryption real. Keep backups, and store the passphrase in a password manager.

**Which banks work?** Anything SimpleFIN Bridge supports (most US and Canadian banks), plus any bank that exports CSV, OFX, QFX or QIF.

**Does the server see my data?** No. It relays sealed batches and never has the key.

**Is there a hosted version?** The web app is hosted on GitHub Pages and runs entirely in your browser. There is no hosted sync service; run your own server.

## Contributing

Bug reports, ideas and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Reporting a vulnerability

Please don't open a public issue. See [SECURITY.md](SECURITY.md).

## License

[Apache-2.0](LICENSE) © Lin8x
