<div align="center">

<img src="docs/images/logo.png" width="112" height="112" alt="FluidBudgeting logo">

# FluidBudgeting

**Take your money back.**

A free budgeting app with no ads, no tracking, and no company reading your bank account.<br>It updates itself, stays hidden until you unlock it, and runs on every device you own.

<a href="https://github.com/Lin8x/FluidBudgeting/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Lin8x/FluidBudgeting?label=release&color=3bb85f&style=for-the-badge"></a> <a href="LICENSE"><img alt="Free and open source" src="https://img.shields.io/badge/free-open%20source-7b4fe0?style=for-the-badge"></a> <img alt="No ads, no tracking" src="https://img.shields.io/badge/no%20ads-no%20tracking-ff2d55?style=for-the-badge"><br><a href="https://github.com/Lin8x/FluidBudgeting/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Lin8x/FluidBudgeting/total?label=downloads&style=flat-square"></a> <a href="https://github.com/Lin8x/FluidBudgeting/actions/workflows/ci.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/Lin8x/FluidBudgeting/ci.yml?label=tests&style=flat-square"></a> <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/github/license/Lin8x/FluidBudgeting?style=flat-square"></a>

<br>

<a href="#windows"><img src="docs/images/get-windows.svg" height="56" alt="Get it for Windows"></a> <a href="#mac"><img src="docs/images/get-mac.svg" height="56" alt="Get it for macOS"></a> <a href="#linux"><img src="docs/images/get-linux.svg" height="56" alt="Get it for Linux"></a><br><a href="#android"><img src="docs/images/get-android.svg" height="56" alt="Get it for Android"></a> <a href="#iphone-and-ipad"><img src="docs/images/get-iphone.svg" height="56" alt="Use it on iPhone or iPad"></a> <a href="#web-app"><img src="docs/images/get-web.svg" height="56" alt="Open the web app"></a> <a href="#self-hosting"><img src="docs/images/get-docker.svg" height="56" alt="Run it with Docker"></a>

</div>

<br>

<p align="center">
  <img src="docs/images/fb-devices.svg" width="600" alt="One private budget on every device. A laptop and a phone show the same made-up budget: net worth $84,210, up $1,320 this month, with groceries at $412 of $600. It runs on Windows, Mac, Linux, Android, iPhone, iPad and any browser, synced end to end encrypted or kept on one device.">
</p>

**Contents:** [Overview](#what-is-fluidbudgeting) · [Features](#features) · [Installation](#installation) ([Android](#android) · [Windows](#windows) · [Mac](#mac) · [Linux](#linux) · [iPhone and iPad](#iphone-and-ipad) · [Web](#web-app) · [Docker](#self-hosting)) · [Building from source](#building-from-source) · [Verifying downloads](#verifying-downloads) · [Self-hosting](#self-hosting) · [Documentation](#documentation) · [Contributing](#contributing) · [Security](#security) · [License](#license)

<br>

# What is FluidBudgeting?

Think of it as **a budget that keeps itself, and keeps quiet.**

- **It shows where your money goes.** Your biggest payments, spending by category and by store, and budgets that tell you when you're ahead of pace.
- **It knows what you're worth.** Bank accounts, cards, loans, investments, your home and your car, added up every day.
- **It tells you what to do next.** A big dashboard with a financial health score, suggestions, the standards planners use (emergency fund, 50/30/20, housing and debt ratios), and ways to cut your biggest costs, from store brands to programs like SNAP when cutting isn't realistic.
- **It knows where you live.** Local inflation for food, housing and energy, future price projections with assumptions you can change, a check of whether a salary covers average and higher-end costs in your area, and pay for your job title.
- **It compares places.** Thinking of moving? See how take-home pay, rent, prices and taxes would change in 57 U.S. cities and every state, using your own spending.
- **It helps you invest.** Look at any one account or several together, see your mix, fees and gains, get a starting plan from your age and goals, and spot concentration, idle cash or pricey funds. General education, not financial advice.
- **It finds help you qualify for.** Federal and Florida benefits (more states coming), matched to your household and income, with links to apply.
- **It tracks goals.** Save up, spend less, pay off a card or reach a net worth, plus this month against last month and last year in dollars and percent.
- **It handles debt.** Credit cards and loans count as debt, with utilization, interest and a highest-rate-first payoff plan.
- **It's yours to shape.** Every feature can be turned off. One-off random charges can be left out of your totals.
- **It looks ahead.** It forecasts your net worth for the next 5 to 40 years, with a careful line, a likely line, and a hopeful line.
- **It updates itself.** Banks, cards and investment prices refresh on their own. You connect once.
- **It stays private.** Everything is encrypted on your device and hidden until you unlock it. There's even a decoy mode, built from your real spending with the vendors you pick left out.

<br>

# Hidden until you unlock it

<p align="center">
  <img src="docs/images/fb-hidden.svg" width="600" alt="Hidden until you unlock it. Three phones. Locked: only a lock and a passphrase box, no names or numbers. With your passphrase: your real budget, net worth $84,210. With the decoy passphrase: believable fake numbers, net worth $3,940. From the outside nobody can tell a decoy exists. Made-up numbers.">
</p>

Your budget says a lot about you: where you live, where you shop, what you earn, and who you pay. So FluidBudgeting shows **nothing** until you unlock it. Not your numbers, and not even your account names.

- **Locked by default.** Unlock with your passphrase, Face ID, Touch ID, your fingerprint or a passkey.
- **Encrypted on your device** with Argon2id and AES-256-GCM. Readable data only exists in memory while it's unlocked.
- **Locks itself** after a few idle minutes and when you switch apps. The app switcher and screen recordings show a blank screen.
- **Hide amounts with one tap** (`Ctrl/⌘ Shift H`) when someone is looking over your shoulder.
- **Wrong guesses get slower and slower.** You can also choose to erase everything after 5, 10 or 20 wrong tries.

## Decoy mode

Sometimes someone makes you open your phone. Set a **second passphrase** and it opens a believable, made-up budget instead, with different accounts and different numbers. Your real budget stays locked.

From the outside, **nobody can tell a decoy exists.** Both are stored the same way, at the same size.

<br>

# It keeps itself up to date

<p align="center">
  <img src="docs/images/fb-automatic.svg" width="600" alt="It keeps itself up to date. Five sources flow into FluidBudgeting on their own: banks and cards every 4 hours, investment prices every hour, home and car values at your growth rate, categories learned from your fixes, and encrypted backups on your schedule. Bank sync is read-only.">
</p>

A budget you have to type in by hand is a budget you stop using. FluidBudgeting does the boring part:

| What | How it stays current | You do |
|---|---|---|
| 🏦 Bank and card payments | [SimpleFIN Bridge](https://beta-bridge.simplefin.org/), every 4 hours | Connect once |
| 📈 Robinhood, Fidelity, Schwab and other brokers | A free [SnapTrade Personal](https://snaptrade.com/personal) key, every 6 hours, read-only | Connect once |
| 💰 Balances | The same sync | Nothing |
| 📈 Investments | Live prices every hour (stocks, funds and crypto) | Add holdings once, or let your broker's sync bring them |
| 📰 Headlines about what you own | Google News, each time you open Investments (off until you turn it on) | Turn it on once |
| 🏠 Home and car | Grows or loses value at the rate you pick | Set the rate once |
| 🏷️ Categories | Learned from your fixes | Fix a store once |
| 📊 Net worth history | A snapshot every day | Nothing |
| 💾 Backups | On your schedule | Pick where they go |
| 📱 Your other devices | End-to-end encrypted sync | Scan a code once |

**Bank sync is read-only.** It can see your money, never move it. SimpleFIN Bridge is a small paid service (about $15 a year) that works with most US and Canadian banks. Don't want it? Import the CSV, OFX, QFX or QIF file your bank already gives you. FluidBudgeting remembers each bank's format.

> [!NOTE]
> **What leaves your device?** Bank sync talks to SimpleFIN directly, and broker sync talks to SnapTrade directly. Price updates and headlines (if you turn them on) send only ticker symbols, like `VTI`. Nothing else leaves your device unless you turn on sync or backups, and those are encrypted first.

<br>

# Fix a store once

<p align="center">
  <img src="docs/images/fb-vendors.svg" width="600" alt="Fix a vendor once. Corner Bean Coffee, 23 payments, moves from Shopping to Dining. All past payments change to Dining, and new ones from your bank land in Dining on their own. You can still override a single payment. Made-up vendor and amounts.">
</p>

Banks label things badly. When a coffee shop shows up as "Shopping", move it to **Dining** once. Every past payment follows, and so does every new one. You can still change a single payment by hand.

FluidBudgeting also finds your **subscriptions and bills** and shows what each one costs you a year.

<br>

# See where you're headed

<p align="center">
  <img src="docs/images/fb-forecast.svg" width="600" alt="See where you're headed. A chart of net worth over the next 30 years with three labeled lines: optimistic, expected and conservative, all starting from $84K today with $1,000 a month added. Made-up numbers.">
</p>

Your **predicted assets** come from your real accounts: each one's growth rate and what you add every month. You get three lines, **conservative, expected and optimistic**, for anywhere from 5 to 40 years. Change a number and see what happens.

<br>

# Jump to your bank

Every account has a button that opens your **bank's or broker's app**, or its website if the app isn't installed. Pay a bill, move money, and come right back. FluidBudgeting has presets for common banks, and you can add your own.

<br>

# Never lose your budget

**Settings → Backups** saves compressed, encrypted backups on a schedule: hourly, daily, weekly or monthly. It keeps as many as you choose and cleans up the rest. If your computer was off, it catches up the next time it opens.

| Where | From the apps | Through your own server |
|---|---|---|
| S3, Backblaze B2, Cloudflare R2, Wasabi, MinIO | ✓ | ✓ |
| WebDAV, Nextcloud | ✓ | ✓ |
| Any web address (HTTP PUT or POST) | ✓ | |
| iCloud Drive or the Files app (iPhone) | ✓ | |
| SFTP, FTP, SMB | | ✓ |
| Google Drive, OneDrive, Dropbox | | ✓ |

**Test connection** checks a destination before you rely on it. **Restore** shows you what's in a backup before it replaces anything.

<br>

# And a lot more

- 🌗 **Light and dark themes** that follow your device.
- ⌨️ **Keyboard shortcuts** for everything (`Ctrl/⌘ 1` to `9` to switch pages, `Ctrl/⌘ L` to lock).
- 🔔 **Alerts** when you go over a budget or a big payment comes in.
- 💱 **Many currencies**, with one main currency for totals.
- 📤 **Your data is yours:** export to JSON or CSV any time.
- 🔗 **Linked devices** you can see and remove in one tap.
- ♿ **Easy to read:** high contrast, screen reader labels, works without a mouse.
- ✈️ **Works offline.** Changes sync when you're back online.

<details>
<summary><b>📸 See real screenshots</b></summary>
<br>
<p align="center">
  <img src="docs/images/screenshot-overview.png" width="860" alt="FluidBudgeting overview with net worth, monthly spending and budgets (real capture with made-up numbers)">
  <br><br>
  <img src="docs/images/screenshot-spending.png" width="620" alt="Spending by category (real capture with made-up numbers)">
  <img src="docs/images/screenshot-mobile.png" width="200" alt="FluidBudgeting on a phone (real capture with made-up numbers)">
</p>
<sub>Real captures. Every name and number is made up.</sub>
</details>

<br>

---

<br>

<a id="get-it"></a>

# Installation

Free. No account. No ads. Pick your device to see the ways to install it. File names stay the same in every release, so these links always get the newest version.

<p align="center">
  <a href="#android"><img src="docs/images/get-android.svg" height="60" alt="Get it for Android"></a>
  <a href="#windows"><img src="docs/images/get-windows.svg" height="60" alt="Get it for Windows"></a>
  <a href="#mac"><img src="docs/images/get-mac.svg" height="60" alt="Get it for Mac"></a>
  <a href="#linux"><img src="docs/images/get-linux.svg" height="60" alt="Get it for Linux"></a>
  <a href="#iphone-and-ipad"><img src="docs/images/get-iphone.svg" height="60" alt="Use it on iPhone or iPad"></a>
  <a href="#web-app"><img src="docs/images/get-web.svg" height="60" alt="Open the web app"></a>
  <a href="#self-hosting"><img src="docs/images/get-docker.svg" height="60" alt="Run it with Docker"></a>
</p>

Or with a package manager or app store:

<p align="center">
  <a href="#homebrew"><img src="docs/images/get-homebrew.svg" height="60" alt="Install with Homebrew"></a>
  <a href="#scoop"><img src="docs/images/get-scoop.svg" height="60" alt="Install with Scoop"></a>
  <a href="#windows-stores"><img src="docs/images/store-winget.svg" height="60" alt="Coming soon to winget"></a>
  <a href="#windows-stores"><img src="docs/images/store-chocolatey.svg" height="60" alt="Coming soon to Chocolatey"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-flathub.svg" height="60" alt="Coming soon to Flathub"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-snap.svg" height="60" alt="Coming soon to the Snap Store"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-aur.svg" height="60" alt="Coming soon to the AUR (Arch Linux)"></a>
  <a href="#android-fdroid"><img src="docs/images/store-fdroid.svg" height="60" alt="Coming soon to F-Droid"></a>
</p>

## Android

For Android 8 or newer. Pick one:

<p align="center">
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting.apk"><img src="docs/images/get-github.svg" height="60" alt="Download the APK from GitHub"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://app/%7B%22id%22%3A%22io.github.lin8x.fluidbudgeting%22%2C%22url%22%3A%22https%3A%2F%2Fgithub.com%2FLin8x%2FFluidBudgeting%22%2C%22author%22%3A%22Lin8x%22%2C%22name%22%3A%22FluidBudgeting%22%2C%22additionalSettings%22%3A%22%7B%5C%22apkFilterRegEx%5C%22%3A%5C%22%5EFluidBudgeting%5C%5C%5C%5C.apk%24%5C%22%7D%22%7D"><img src="docs/images/get-obtainium.svg" height="60" alt="Get it with Obtainium"></a>
  <a href="#android-fdroid"><img src="docs/images/store-fdroid.svg" height="60" alt="Coming soon to F-Droid"></a>
</p>

- **From GitHub:** download `FluidBudgeting.apk` on your phone, open it, and tap **Install**. If your phone asks, allow installs from your browser. FluidBudgeting checks for updates itself in **Settings → About and updates**.
- <a id="android-obtainium"></a>**With Obtainium:** Obtainium installs FluidBudgeting from GitHub and keeps it up to date for you. With Obtainium on your phone, tap **Get it with Obtainium**. That button opens a page on Obtainium's own website, which has ads and analytics. To skip it, open Obtainium, tap **Add app**, paste `https://github.com/Lin8x/FluidBudgeting`, and set **Filter APKs by regular expression** to `^FluidBudgeting\.apk$`.
- <a id="android-fdroid"></a>**F-Droid and Google Play:** coming soon. The F-Droid metadata is ready and waiting to be accepted.

## Windows

For Windows 10 or 11. Pick one:

<p align="center">
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64-setup.exe"><img src="docs/images/get-github.svg" height="60" alt="Download the .exe from GitHub"></a>
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64.msi"><img src="docs/images/get-msi.svg" height="60" alt="Download the .msi installer"></a>
  <a href="#windows-command"><img src="docs/images/get-command.svg" height="60" alt="Install with one command"></a>
  <a href="#scoop"><img src="docs/images/get-scoop.svg" height="60" alt="Install with Scoop"></a>
</p>

<p align="center">
  <a href="#windows-stores"><img src="docs/images/store-winget.svg" height="60" alt="Coming soon to winget"></a>
  <a href="#windows-stores"><img src="docs/images/store-chocolatey.svg" height="60" alt="Coming soon to Chocolatey"></a>
</p>

- **From GitHub:** download `FluidBudgeting-windows-x64-setup.exe` and open it. It installs for you only, with no administrator needed.
- **Installer (.msi):** [`FluidBudgeting-windows-x64.msi`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64.msi), for IT departments and managed computers.
- **Portable:** [`FluidBudgeting-windows-x64-portable.zip`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-windows-x64-portable.zip). Unzip it anywhere, even a USB drive, and open **FluidBudgeting.exe**. Nothing is installed, and it updates itself in place.
- <a id="scoop"></a>**With Scoop:** `scoop bucket add fluidbudgeting https://github.com/Lin8x/FluidBudgeting`, then `scoop install fluidbudgeting`. Update with `scoop update fluidbudgeting`; remove with `scoop uninstall fluidbudgeting`.
- <a id="windows-stores"></a>**winget and Chocolatey:** coming soon (`winget install Lin8x.FluidBudgeting`, `choco install fluidbudgeting`).
- <a id="windows-command"></a>**With one command:** open PowerShell and paste this. It checks the download's signature first, puts FluidBudgeting in your Start menu, and needs no administrator. Run it again to update.

  ```powershell
  irm https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.ps1 | iex
  ```

  To remove it: `& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.ps1))) -Uninstall`
- **Microsoft Store:** coming soon.

> [!NOTE]
> **"Windows protected your PC"?** FluidBudgeting isn't signed with a paid certificate yet, so Windows SmartScreen may warn you the first time. Click **More info**, then **Run anyway**. To be sure your copy is genuine, [check it first](docs/verify.md).

## Mac

For Macs with Apple silicon or Intel, macOS 11 or newer. Pick one:

<p align="center">
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-macos-universal.dmg"><img src="docs/images/get-github.svg" height="60" alt="Download the .dmg from GitHub"></a>
  <a href="#homebrew"><img src="docs/images/get-homebrew.svg" height="60" alt="Install with Homebrew"></a>
  <a href="#mac-command"><img src="docs/images/get-command.svg" height="60" alt="Install with one command"></a>
</p>

- **From GitHub:** download `FluidBudgeting-macos-universal.dmg` (it works on Apple silicon and Intel), open it, and drag **FluidBudgeting** to **Applications**.
- <a id="homebrew"></a>**With Homebrew:** open Terminal and paste this:

  ```bash
  brew install --cask lin8x/tap/fluidbudgeting
  ```

  To update: `brew upgrade --cask fluidbudgeting`. To remove it: `brew uninstall --cask fluidbudgeting`.
- <a id="mac-command"></a>**With one command:** open Terminal and paste this. It checks the download's signature first and installs the app in Applications. Run it again to update.

  ```bash
  curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.sh | sh
  ```

  To remove it, add `-s -- --uninstall` after `sh`.

> [!NOTE]
> **"Apple cannot check it for malicious software"?** FluidBudgeting isn't notarized yet (that needs a paid Apple developer account). Right-click the app, choose **Open**, then **Open** again. On macOS 15 and newer, open it once, then go to **System Settings → Privacy & Security** and click **Open Anyway**. Homebrew and the one command do this for you.

## Linux

For 64-bit PCs (x86_64) and ARM64. Pick one:

<p align="center">
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-amd64.deb"><img src="docs/images/get-deb.svg" height="60" alt="Download the .deb for Debian or Ubuntu"></a>
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.rpm"><img src="docs/images/get-rpm.svg" height="60" alt="Download the .rpm for Fedora or openSUSE"></a>
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.AppImage"><img src="docs/images/get-appimage.svg" height="60" alt="Download the AppImage for any Linux"></a>
  <a href="#linux-command"><img src="docs/images/get-command.svg" height="60" alt="Install with one command"></a>
</p>

<p align="center">
  <a href="#linux-app-stores"><img src="docs/images/store-snap.svg" height="60" alt="Coming soon to the Snap Store"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-flathub.svg" height="60" alt="Coming soon to Flathub"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-aur.svg" height="60" alt="Coming soon to the AUR (Arch Linux)"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-copr.svg" height="60" alt="Coming soon to Fedora COPR"></a>
  <a href="#linux-app-stores"><img src="docs/images/store-obs.svg" height="60" alt="Coming soon to the openSUSE Build Service"></a>
</p>

- **From GitHub:** download the file for your system:
  - **Debian or Ubuntu** (22.04 and newer): [`FluidBudgeting-linux-amd64.deb`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-amd64.deb) ([ARM64](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-arm64.deb)), then `sudo apt install ./FluidBudgeting-linux-amd64.deb`
  - **Fedora or openSUSE:** [`FluidBudgeting-linux-x86_64.rpm`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.rpm) ([ARM64](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-aarch64.rpm)), then `sudo dnf install ./FluidBudgeting-linux-x86_64.rpm` (or `sudo zypper install` on openSUSE)
  - **Any other Linux:** [`FluidBudgeting-linux-x86_64.AppImage`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.AppImage) ([ARM64](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-aarch64.AppImage)). Allow it to run (right-click → **Properties → Allow executing**, or `chmod +x` it), and open it. It updates itself.
  - **Any Linux, no install:** [`FluidBudgeting-linux-x86_64.tar.gz`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-linux-x86_64.tar.gz). Unpack it and run `FluidBudgeting/fluidbudgeting`.
  - **Nix or NixOS:** `nix run github:Lin8x/FluidBudgeting`
- <a id="linux-command"></a>**With one command:** paste this in a terminal. It checks the download's signature first, adds FluidBudgeting to your app menu, and needs no sudo. Run it again to update.

  ```bash
  curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.sh | sh
  ```

  To remove it, add `-s -- --uninstall` after `sh`.
- <a id="linux-app-stores"></a>**From an app store, with automatic updates:** coming soon. FluidBudgeting is packaged for the **Snap Store**, **Flathub**, the **AUR** (Arch Linux), **Fedora COPR** and the **openSUSE Build Service**, and is waiting to be published to each one. Until then, use a file above or the one command.

## iPhone and iPad

For iOS and iPadOS 17 or newer. The iPhone app is a real native app with Face ID, built on the same core as every other version. Pick one:

<p align="center">
  <a href="https://lin8x.github.io/FluidBudgeting/altstore.json"><img src="docs/images/get-altstore.svg" height="60" alt="Add the AltStore or SideStore source"></a>
  <a href="https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-iOS-Xcode.zip"><img src="docs/images/get-xcode.svg" height="60" alt="Download the Xcode project"></a>
  <a href="#web-app"><img src="docs/images/get-web.svg" height="60" alt="Use the web app"></a>
</p>

- **With AltStore or SideStore:** add the source `https://lin8x.github.io/FluidBudgeting/altstore.json`, then install FluidBudgeting. Updates show up in AltStore.
- **With your own Apple ID, in Xcode:** on a Mac, download [`FluidBudgeting-iOS-Xcode.zip`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-iOS-Xcode.zip), fill in two lines in `Signing.xcconfig`, plug in your iPhone, and press **Run**. [Step by step](apps/ios/BUILD-iOS.md).
- **Other sideloading tools:** use the unsigned [`FluidBudgeting.ipa`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting.ipa).
- **As a web app, no install:** open the [web app](https://lin8x.github.io/FluidBudgeting/) in Safari and tap **Share → Add to Home Screen**.
- **TestFlight and the App Store:** coming soon.

Apple limits what apps can do in the background, so on iPhone your banks and prices refresh whenever you open the app.

## Web app

Open **[lin8x.github.io/FluidBudgeting](https://lin8x.github.io/FluidBudgeting/)** in any modern browser, and install it from the address bar if you like. It runs entirely in your browser, and your data stays there, encrypted. For bank sync in the browser, you need your own [server](#self-hosting), because browsers can't reach SimpleFIN directly.

## Updating and uninstalling

- **Updates:** FluidBudgeting checks once a day, tells you, and installs when you say so. Change it in **Settings → About and updates**: how often to check, download on its own, or the beta channel. Before anything installs, it saves a copy of your encrypted data so you can go back.
- **Package managers:** Homebrew, Scoop, Nix and the other stores update FluidBudgeting the usual way; the app shows you the command.
- **Uninstalling:** each section above says how. Your encrypted data stays in your user folder unless you remove it (the one-command installers take `--purge`). Make a backup first if you want to keep your budget.

<br>

---

<br>

# A note from the person who made this

I'm one person, not a company.

I wanted a budgeting app that updated itself, worked on all my devices, and didn't hand my bank account to an advertiser. I couldn't find one I trusted. So I built it.

**I used AI tools to help write the code**, and I want to be upfront about that. Here is why I think you can still trust it: every line is public. You don't have to take my word for anything. Anyone can read the code, test it, and tell me what is wrong, and I will fix it.

There are no ads here and nothing to buy. I just think your money, and what it says about you, should belong to you.

<br>

---

<br>

# Features

Spending, budgets, subscriptions, net worth, investments and forecasts; automatic bank, card and price updates; encrypted, hidden-until-unlocked storage with a decoy; end-to-end encrypted sync; scheduled backups; links to your bank's app; on Windows, Mac, Linux, Android, iPhone, iPad and the web. [How it's built →](docs/architecture.md)

## Building from source

```sh
./scripts/setup.sh          # tools and libraries (Rust, pnpm, wasm-bindgen; --android, --ios for mobile)
./scripts/doctor.sh         # checks your setup and says how to fix anything missing
./scripts/dev.sh            # the web app at http://localhost:5173 (also: desktop, server, android, ios)
./scripts/build.sh desktop  # or: web, server, android, ios, docker, all
./scripts/test.sh           # all the tests (--e2e drives a real browser)
./scripts/release.sh        # waits for green CI, tags, and watches until the release is live
./scripts/release-status.sh # where the latest release is: each build job, and the link once it's live
```

There's also a command line tool, `fluidbudgeting-cli`, for scripts and exports. See [docs/api.md](docs/api.md).

## Verifying downloads

Every release has `SHA256SUMS` with the SHA-256 of every file, signed with the OpenPGP release key (`SHA256SUMS.asc`; the public key is [`docs/release-key.asc`](docs/release-key.asc) and on keys.openpgp.org). In-app updates are signed with minisign, the Android app with a pinned certificate, and the Docker image with cosign. Each release also has an SBOM and build provenance. **Settings → About and updates** shows the release key's fingerprint. [How to check any download →](docs/verify.md)

## Self-hosting

Run FluidBudgeting's server on your own machine or home server. It syncs your devices (it only ever sees encrypted data), serves the web app, connects to your bank for the browser, and runs backups to destinations like Google Drive or SFTP. It runs anywhere Docker does, even a Raspberry Pi (x86-64 and ARM64).

<p align="center">
  <a href="#self-hosting"><img src="docs/images/get-docker.svg" height="60" alt="Host it with Docker"></a>
</p>

```sh
curl -fsSLO https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/compose.yaml
docker compose up -d
```

Or without Compose:

```sh
docker run -d --name fluidbudgeting -p 127.0.0.1:8080:8080 \
  -v fluidbudgeting-data:/data --restart unless-stopped ghcr.io/lin8x/fluidbudgeting:latest
```

Open <http://localhost:8080>. Health checks: `/healthz` and `/readyz`; Prometheus metrics at `/metrics`.

Ready-made setups: [Portainer](deploy/portainer/stack.yml), [Unraid](deploy/unraid/fluidbudgeting.xml), [TrueNAS SCALE](deploy/truenas/app.yaml) and [CasaOS](deploy/casaos/docker-compose.yml), plus HTTPS with [Caddy](deploy/proxy/Caddyfile), [nginx](deploy/proxy/nginx.conf) or [Traefik](deploy/proxy/traefik.yml). [Full self-hosting guide →](docs/self-hosting.md) (HTTPS, single sign-on, linking devices)

## Documentation

| | |
|---|---|
| 🏠 [Self-hosting](docs/self-hosting.md) | Docker, Portainer, HTTPS, sign-in and sync. |
| 🧱 [Architecture](docs/architecture.md) | How the apps, the shared core and sync fit together. |
| 🔌 [REST API and CLI](docs/api.md) | Script against FluidBudgeting. |
| ✅ [Verifying downloads](docs/verify.md) | Checksums, signatures and the SBOM. |
| 📱 [Build the iPhone app](apps/ios/BUILD-iOS.md) | Install it with your own Apple ID. |
| 📝 [Changelog](CHANGELOG.md) | What changed in each version. |

Built with <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white"> <img alt="Tauri" src="https://img.shields.io/badge/Tauri-24C8D8?logo=tauri&logoColor=white"> <img alt="Svelte" src="https://img.shields.io/badge/Svelte-FF3E00?logo=svelte&logoColor=white"> <img alt="Swift" src="https://img.shields.io/badge/SwiftUI-F05138?logo=swift&logoColor=white"> <img alt="WebAssembly" src="https://img.shields.io/badge/WebAssembly-654FF0?logo=webassembly&logoColor=white"> <img alt="Docker" src="https://img.shields.io/badge/Docker-2496ED?logo=docker&logoColor=white">

## Contributing

Everyone is welcome, and you don't have to write code to help.

| | |
|---|---|
| 🐛 **Report a bug** | [Open an issue](https://github.com/Lin8x/FluidBudgeting/issues/new/choose) with what you did and what happened. |
| 💡 **Suggest an idea** | [Open an issue](https://github.com/Lin8x/FluidBudgeting/issues/new/choose) and tell us what you'd like. |
| 🏦 **Test with your bank** | Tell us how sync or import works with your bank's files. |
| 🧑‍💻 **Write code** | Fix a bug or build a feature, then open a pull request. |

Fork the repo, run `./scripts/setup.sh`, make your change, run `./scripts/test.sh`, and open a pull request (add a screenshot for screen changes). Please use made-up names and numbers in screenshots and tests, never real financial data. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).

## Security

Found a security problem? Please report it privately, as described in [SECURITY.md](SECURITY.md). FluidBudgeting has no telemetry and no crash reporting.

## License

FluidBudgeting is free and open source under the [Apache License 2.0](LICENSE).

<div align="center">
<br>
<img src="docs/images/logo.png" width="40" alt=""><br>
<sub>Made with 💚 for everyone who wants to know where their money goes.</sub>
</div>
