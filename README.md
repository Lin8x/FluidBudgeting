<div align="center">

<img src="docs/images/logo.png" width="112" height="112" alt="FluidBudgeting logo">

# FluidBudgeting

**Take your money back.**

A free budgeting app with no ads, no tracking, and no company reading your bank account.<br>It updates itself, tells you what to do next, stays hidden until you unlock it, and runs on every device you own.

<a href="https://github.com/Lin8x/FluidBudgeting/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Lin8x/FluidBudgeting?label=release&color=3bb85f&style=for-the-badge"></a> <a href="LICENSE"><img alt="Free and open source" src="https://img.shields.io/badge/free-open%20source-7b4fe0?style=for-the-badge"></a> <img alt="No ads, no tracking" src="https://img.shields.io/badge/no%20ads-no%20tracking-ff2d55?style=for-the-badge"><br><a href="https://github.com/Lin8x/FluidBudgeting/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Lin8x/FluidBudgeting/total?label=downloads&style=flat-square"></a> <a href="https://github.com/Lin8x/FluidBudgeting/actions/workflows/ci.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/Lin8x/FluidBudgeting/ci.yml?label=tests&style=flat-square"></a> <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/github/license/Lin8x/FluidBudgeting?style=flat-square"></a>

<br>

<a href="#windows"><img src="docs/images/get-windows.svg" height="56" alt="Get it for Windows"></a> <a href="#mac"><img src="docs/images/get-mac.svg" height="56" alt="Get it for macOS"></a> <a href="#linux"><img src="docs/images/get-linux.svg" height="56" alt="Get it for Linux"></a><br><a href="#android"><img src="docs/images/get-android.svg" height="56" alt="Get it for Android"></a> <a href="#iphone-and-ipad"><img src="docs/images/get-iphone.svg" height="56" alt="Use it on iPhone or iPad"></a> <a href="#web-app"><img src="docs/images/get-web.svg" height="56" alt="Install the web app"></a> <a href="#self-hosting"><img src="docs/images/get-docker.svg" height="56" alt="Run it with Docker"></a>
<br><a href="https://github.com/Lin8x/FluidBudgeting/releases"><img src="docs/images/get-releases.svg" height="56" alt="All releases and downloads"></a>

</div>

<br>
<p align="center">
  <img src="docs/images/card-1.webp" width="32%" alt="Your money, at a glance. What you have, what you spent and what's coming up.">
  <img src="docs/images/card-2.webp" width="32%" alt="Decide once, then let it run. Split each paycheck between needs, wants and savings.">
  <img src="docs/images/card-3.webp" width="32%" alt="See where it went. Spending by category, added up for you.">
  <br><sub>Every name and number is made up.</sub>
</p>

**Contents:** [What it does](#what-it-does) · [Getting started](#getting-started) · [Privacy](#private-by-design) · [Automatic updates](#it-keeps-itself-up-to-date) · [Installation](#installation) ([Android](#android) · [Windows](#windows) · [Mac](#mac) · [Linux](#linux) · [iPhone and iPad](#iphone-and-ipad) · [Web](#web-app) · [Docker](#self-hosting)) · [Why I made this](#why-i-made-this) · [For developers](#for-developers) · [Contributing](#contributing) · [Security](#security) · [License](#license)

<br>

# What it does


Most budgeting apps start with a good evening. You type in what you spent, sort it into categories and feel on top of things, and by the third week you've stopped opening it. The ones that fill themselves in often charge you every month, or want to know more about your money than you'd tell a friend.

FluidBudgeting connects to your banks once, then keeps a budget up to date for you. It tells you where your money went, what to do next, and how to put the good habits on autopilot.

<p align="center">
  <img src="docs/images/how-it-works.svg" width="600" alt="A paycheck of 2,000 dollars drops in and splits into three jars: 1,000 for needs, 600 for fun and 400 for savings.">
</p>

<table>
<tr>
<td width="50%" valign="top"><h3>🏠 See where you stand</h3>What you have, owe and spent.</td>
<td width="50%" valign="top"><h3>🧾 See where it went</h3>By type, by store and by bill.</td>
</tr>
<tr>
<td width="50%" valign="top"><h3>🎯 Make a plan</h3>Pick a split and set it up once.</td>
<td width="50%" valign="top"><h3>🔔 Spot what you pay for</h3>Every subscription in one list.</td>
</tr>
<tr>
<td width="50%" valign="top"><h3>📈 Watch your savings grow</h3>All your accounts and investments.</td>
<td width="50%" valign="top"><h3>💬 Just ask</h3>“Why is my spending up?”</td>
</tr>
<tr>
<td width="50%" valign="top"><h3>🏡 Thinking of moving?</h3>Compare the cost of two cities.</td>
<td width="50%" valign="top"><h3>🔒 Keep it private</h3>Hidden until you unlock it.</td>
</tr>
</table>

<details>
<summary><b>See every feature</b></summary>
<br>

| | |
|---|---|
| 🏠 **Home** | Net worth, what you've spent against last month or last year, pending payments, card use, and an **Ask box** that answers questions like *"Why is my spending up?"* or *"How do I set up 50/30/20?"* in plain English. |
| 🧾 **Activity** | Spending by category and by store, every transaction, subscriptions and bills, and what each one costs you a year. Fix a store's category once and every past and future payment follows. |
| 🎯 **Plan** | Budgets that tell you when you're ahead of pace, goals (save up, spend less, pay off a card), and **Automate**: pick a split like 50/30/20 and get the exact amount to move each payday, with step-by-step guides for your bank, app or payroll system. |
| 🏦 **Wealth** | Every account, card and loan, your investments with fees and mix, a **portfolio plan** from your age and goals, and a 5 to 40 year forecast. Buttons jump straight to your bank's app. |
| ✨ **Insights** | A financial health score, suggestions ranked by how much they save, money standards (emergency fund, 50/30/20, housing and debt ratios), local inflation, a salary check for your job, benefits you may qualify for, and a **moving calculator** for about 200 U.S. cities. |

<b>Automate your split.</b> Choose 50/30/20, 60/20/20, 70/20/10, 40/30/30, pay yourself first, or your own. FluidBudgeting works out each transfer from your real income and walks you through setting it up at Chase, Bank of America, Wells Fargo, Capital One, Ally, SoFi, Chime, Fidelity and 15 more, or by splitting your paycheck in ADP, Workday, Gusto or Paychex.

<b>Understand your investments.</b> Look at one account or several together, see your mix, fees and gains, compare with a starting plan for your age, and spot concentration, idle cash or pricey funds. Headlines about what you own are optional. General education, not financial advice.

<b>Thinking of moving?</b> Pick a city and state for where you live and where you might go. See how rent, prices, sales and income tax, and take-home pay would change, based on your own spending.

<b>See where it goes.</b> Spending by category and store, compared with any earlier period, with one-off random charges left out if you like.

Every feature can be turned off in **Settings → Features**.

</details>

<p align="center">
  <img src="docs/images/screenshot-overview.png" width="860" alt="The FluidBudgeting home screen on a computer: net worth, money spent this month, pending payments and card use, an Ask box, and a plain-language spending summary. Every name and number is made up.">
</p>

<table>
<tr>
<td width="50%"><img src="docs/images/screenshot-automate.png" alt="The Automate screen: a 50/30/20 split of $6,292 a month take-home pay into $1,452 for needs, $871 for wants and $581 for savings per paycheck, a checklist of transfers to set up, and step-by-step bank instructions. Made-up numbers."><br><sub>Split your pay</sub></td>
<td width="50%"><img src="docs/images/screenshot-investments.png" alt="Investments for two accounts: market value, gain, fund fees, what stands out, and ideas like trimming a single stock that's 10% of the portfolio. Made-up holdings."><br><sub>See your investments</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/screenshot-moving.png" alt="The moving calculator comparing Tampa, Florida with Austin, Texas: take-home pay, monthly costs and money left over each month, with a category-by-category table. Made-up spending."><br><sub>Compare two cities</sub></td>
<td width="50%"><img src="docs/images/screenshot-spending.png" alt="Spending by category for the month with a bar chart and a list of categories. Made-up numbers."><br><sub>See where it goes</sub></td>
</tr>
</table>

<br>

# Getting started

<p align="center">
  <img src="docs/images/screenshot-onboarding.png" width="220" alt="The welcome screen of the intro on a phone. Made-up data behind it.">
  <img src="docs/images/screenshot-mobile.png" width="220" alt="The home screen on an Android phone. Made-up numbers.">
  <img src="docs/images/screenshot-mobile-settings.png" width="220" alt="Settings on a phone: a list of sections with icons, plus Hide amounts and Lock now.">
  <img src="docs/images/screenshot-mobile-automate.png" width="220" alt="The Automate screen on a phone in dark mode. Made-up numbers.">
</p>

1. **[Install it](#installation)** on any device and choose a passphrase. Want to look around first? Tick **Start with sample data** for a budget full of made-up numbers.
2. **A short intro** walks you through the rest: turning on fingerprint, Face ID, Touch ID or Windows Hello, telling FluidBudgeting your city, age and income (so salary checks, local prices and the investing plan fit you), connecting your banks, and picking a budget split.
3. **That's it.** Transactions, balances and prices refresh on their own. Open **Plan → Automate** when you're ready to set up automatic transfers. You can replay the intro from **Settings → General**.

<br>

# Private by design

<p align="center">
  <img src="docs/images/fb-hidden.svg" width="600" alt="Hidden until you unlock it. Three phones. Locked: only a lock and a passphrase box, no names or numbers. With your passphrase: your real budget, net worth $84,210. With the decoy passphrase: believable fake numbers, net worth $3,940. From the outside nobody can tell a decoy exists. Made-up numbers.">
</p>

Your budget says a lot about you: where you live, where you shop, what you earn and who you pay. So FluidBudgeting shows **nothing** until you unlock it, not even your account names.

- **Locked by default.** Unlock with your passphrase, your fingerprint, Face ID, Touch ID, Windows Hello or a passkey. After your first unlock, FluidBudgeting offers to turn on whichever one your device has.
- **Encrypted on your device** with XChaCha20-Poly1305 and a 256 MiB Argon2id key stretch, using audited RustCrypto libraries. Readable data only exists in memory while it's unlocked. Backups are encrypted by default. [How it works →](docs/crypto.md)
- **Locks itself** after a few idle minutes and when you switch apps. The app switcher and screen recordings show a blank screen.
- **Hide amounts with one tap** (`Ctrl/⌘ Shift H`, or **Settings → Hide amounts** on a phone) when someone is looking over your shoulder.
- **Wrong guesses get slower and slower.** You can also choose to erase everything after 5, 10 or 20 wrong tries.
- **Decoy mode.** Set a second passphrase and it opens a believable, made-up budget instead, built from your real spending with the stores you pick left out. From the outside, nobody can tell a decoy exists.
- **No ads, no tracking, no telemetry, no account.** There's no company in the middle.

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
| 📈 Investment prices | Live prices every hour (stocks, funds and crypto) | Nothing |
| 📰 Headlines about what you own | Google News, when you open Investments (off until you turn it on) | Turn it on once |
| 🏠 Home and car | Grows or loses value at the rate you pick | Set the rate once |
| 🏷️ Categories | Learned from your fixes | Fix a store once |
| 📊 Net worth history | A snapshot every day | Nothing |
| 💾 Backups | Encrypted, on your schedule, to S3, B2, R2, WebDAV, Nextcloud, iCloud Drive and more | Pick where they go |
| 📱 Your other devices | End-to-end encrypted sync | Scan a code once |

**Bank sync is read-only.** It can see your money, never move it. SimpleFIN Bridge is a small paid service (about $15 a year) that works with most U.S. and Canadian banks. Don't want it? Import the CSV, OFX, QFX or QIF file your bank already gives you. FluidBudgeting remembers each bank's format.

> [!NOTE]
> **What leaves your device?** Bank sync talks to SimpleFIN directly, and broker sync talks to SnapTrade directly. Price updates and headlines (if you turn them on) send only ticker symbols, like `VTI`. Nothing else leaves your device unless you turn on sync or backups, and those are encrypted first.

<br>

# And a lot more

- 🌗 **Light and dark themes** that follow your device, and layouts made for phones, tablets and big screens.
- ⌨️ **Keyboard shortcuts** for everything (`Ctrl/⌘ 1` to `9` to switch pages, `Ctrl/⌘ L` to lock).
- 🔔 **Alerts** when you go over a budget or a big payment comes in.
- 💳 **Debt planner** with utilization, interest and a highest-rate-first payoff plan.
- 🎁 **Benefits finder** for federal and Florida programs (more states coming), with links to apply.
- 💱 **Many currencies**, with one main currency for totals.
- 📤 **Your data is yours:** export to JSON or CSV any time.
- ♿ **Easy to read:** high contrast, screen reader labels, works without a mouse.
- ✈️ **Works offline.** Changes sync when you're back online.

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
  <a href="#web-app"><img src="docs/images/get-web.svg" height="60" alt="Install the web app"></a>
  <a href="#self-hosting"><img src="docs/images/get-docker.svg" height="60" alt="Run it with Docker"></a>
</p>

<p align="center">
  <a href="https://github.com/Lin8x/FluidBudgeting/releases"><img src="docs/images/get-releases.svg" height="60" alt="All releases and downloads"></a>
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
- **As a web app:** [host the web app](#web-app) yourself, open it in Safari and tap **Share → Add to Home Screen**.
- **TestFlight and the App Store:** coming soon.

Apple limits what apps can do in the background, so on iPhone your banks and prices refresh whenever you open the app.

## Web app

FluidBudgeting also runs as an installable web app (a PWA) that you host yourself. It runs entirely in the browser, works offline once installed, and keeps your data encrypted in that browser.

**1. Host it** (pick one). Browsers only install web apps from an `https://` address, or from `localhost`:

- **With your FluidBudgeting server (recommended).** The [Docker server](#self-hosting) serves the web app at its own address. Put it behind HTTPS (ready-made [Caddy](deploy/proxy/Caddyfile), [nginx](deploy/proxy/nginx.conf) and [Traefik](deploy/proxy/traefik.yml) setups) and you get bank sync in the browser and syncing with your other devices too.
- **Just the web app, on any web host.** Download [`FluidBudgeting-web.zip`](https://github.com/Lin8x/FluidBudgeting/releases/latest/download/FluidBudgeting-web.zip), unzip it, and put the files on any static HTTPS host: a NAS or home server, Caddy, nginx, or a static hosting service. It works from any folder, so `https://example.com/budget/` is fine.
- **On one computer, to try it.** Unzip `FluidBudgeting-web.zip`, open a terminal in that folder, run `python3 -m http.server 8080 --bind 127.0.0.1`, and go to <http://localhost:8080>.

**2. Install it.** Open your address, then:

| Browser | How |
|---|---|
| Chrome or Edge on Windows, Mac, Linux or ChromeOS | Click the install icon at the right of the address bar (or **⋮ → Cast, save and share → Install page as app** in Chrome, **⋯ → Apps → Install this site as an app** in Edge) |
| Chrome on Android | **⋮ → Add to Home screen → Install** |
| Safari on iPhone or iPad | **Share → Add to Home Screen** |
| Safari on Mac (macOS 14 or newer) | **File → Add to Dock** |
| Firefox | Firefox on Android: **⋮ → Add to Home screen**. Desktop Firefox can't install web apps, so use it in a tab or install from Chrome or Edge |

**3. Keep it updated.** When a new version comes out, replace the files with the new `FluidBudgeting-web.zip` (or update the Docker image). The installed app switches to the new version the next time it opens.

> [!NOTE]
> The web app stores your encrypted budget in that browser, for that address. Clearing the site's data in the browser deletes it, so set up [backups](#it-keeps-itself-up-to-date) or sync first. Bank sync in the browser needs your own server, because browsers can't reach SimpleFIN directly.

## Updating and uninstalling

- **Updates:** FluidBudgeting checks once a day, tells you, and installs when you say so. Change it in **Settings → About and updates**: how often to check, download on its own, or the beta channel. Before anything installs, it saves a copy of your encrypted data so you can go back.
- **Package managers:** Homebrew, Scoop, Nix and the other stores update FluidBudgeting the usual way; the app shows you the command.
- **Uninstalling:** each section above says how. Your encrypted data stays in your user folder unless you remove it (the one-command installers take `--purge`). Make a backup first if you want to keep your budget.

<br>

---

<br>

# For developers

Spending, budgets, investments and every calculation live in one Rust core (`crates/core`). The desktop and Android apps (Tauri), the web app (Svelte and WebAssembly) and the iPhone app (SwiftUI) all call the same core, so every device gives the same answers. [How it's built →](docs/architecture.md)

## Building from source

```sh
./scripts/setup.sh          # tools and libraries (Rust, pnpm, wasm-bindgen; --android, --ios for mobile)
./scripts/doctor.sh         # checks your setup and says how to fix anything missing
./scripts/dev.sh            # the web app at http://localhost:5173 (also: desktop, server, android, ios)
./scripts/build.sh desktop  # or: web, server, android, ios, docker, all
./scripts/test.sh           # all the tests (--e2e drives a real browser)
./scripts/release.sh        # waits for green CI, tags, and watches until the release is live
./scripts/release-status.sh # where the latest release is: each build job, and the link once it's live
./scripts/mockup-status.sh  # which UI mockups in mockups/ are approved, drafts, current or stale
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

<br>

---

# Why I made this

I wanted a budgeting app that kept itself up to date, worked on all my devices and didn't hand my bank account to an advertiser. I couldn't find one I trusted, so I built it.

In 2022 a man told Tim Cook that he couldn't send his mum certain videos, because he had an iPhone and she didn't, and asked if Apple would fix it. Cook's answer was ["Buy your mom an iPhone."](https://www.npr.org/2022/09/08/1121756012/iphone-android-text-message-green-blue-tim-cook) Apple had already talked about this in private. Years before, one of its executives [wrote in an email](https://www.theverge.com/2021/4/9/22375128/apple-imessage-android-eddy-cue-emails-epic-deposition) that putting iMessage on Android would make it easier for iPhone families to give their kids Android phones. The green bubble was a decision, and it sells iPhones.

Samsung does its own version of this. It ran ads making fun of Apple for taking away the headphone jack, and when it took away its own, it [quietly took the ads down](https://appleinsider.com/articles/19/08/08/samsung-removes-ads-mocking-apple-after-removing-headphone-jack).

After a while you see it everywhere. Your phone or your app won't do some ordinary thing, and you assume it must be hard. Usually it isn't. Somebody worked out that they'd make more money if you couldn't. That bothers me, because tech is the one place where a person with an idea can make almost anything, and most people only ever get to see the fences. You should have some of that freedom too.

So I want there to be free, open source versions of the apps we use every day. They should be safe, with all the code out in the open so anyone can check it. You should be able to back them up, and they should feel good enough that you'd put them on your mum's phone. I build them with AI because that's the quickest way for me to get an app to that point, keep it free, and still add the things people ask for. If something is missing or broken, [tell me](https://github.com/Lin8x/FluidBudgeting/issues).

If you'd like to help me keep going, you can [support me on PayPal](https://paypal.me/parprogrammer) (@parprogrammer). The apps stay free either way.

<br>

---

<br>

<div align="center">
<br>
<img src="docs/images/logo.png" width="40" alt=""><br>
<sub>Made with 💚 for everyone who wants to know where their money goes.</sub>
</div>
