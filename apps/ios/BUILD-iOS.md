# Build FluidBudgeting for iPhone and iPad with Xcode

This is for people who want to install FluidBudgeting with their own Apple ID instead of
AltStore or SideStore. You need a Mac with Xcode 16 or later. A free Apple ID is enough.

## 1. Open the project

1. Unzip `FluidBudgeting-iOS-Xcode.zip`.
2. Double-click `FluidBudgeting.xcodeproj`.

The shared Rust core is already built and included (`Frameworks/FluidBudgetingCore.xcframework`),
so you don't need Rust installed.

## 2. Edit `Signing.xcconfig`

It's the only file you need to change. Open it in Xcode or any text editor and fill in two lines:

```
FB_TEAM = AB12CD34EF
FB_BUNDLE_ID = com.yourname.fluidbudgeting
```

* **FB_TEAM**: in Xcode open **Settings > Accounts**, add your Apple ID if it isn't there, select it
  and copy the Team ID (10 letters and numbers). For a free Apple ID the team is called
  "Your Name (Personal Team)".
* **FB_BUNDLE_ID**: anything unique to you, like `com.alex.fluidbudgeting`. Apple refuses ids
  someone else already registered.

## 3. Run it on your device

1. Plug in your iPhone or iPad (or pair it over Wi-Fi) and unlock it.
2. Pick it in the device menu at the top of the Xcode window.
3. Press **Run** (⌘R).
4. The first time, iOS asks you to trust the developer: open **Settings > General > VPN & Device
   Management**, tap your Apple ID and tap **Trust**. On iOS 16 and later also turn on
   **Settings > Privacy & Security > Developer Mode** and restart when asked.

## How long it lasts

* **Free Apple ID**: the app runs for **7 days**, then iOS stops opening it. Press Run again to
  renew. Your data stays, because it lives in the app's encrypted vault on the device, as long as you
  keep the same bundle id.
* **Paid Apple Developer Program**: one year.

## Updating

The app checks GitHub for new versions once a day and tells you. To update, download the new
`FluidBudgeting-iOS-Xcode.zip`, copy your `Signing.xcconfig` into it, and press Run. Keep the same
bundle id so iOS treats it as the same app and keeps your data.

## Verify what you downloaded

Every release file is listed in `SHA256SUMS`, which is signed with the FluidBudgeting release key.
See [docs/verify.md](https://github.com/Lin8x/FluidBudgeting/blob/main/docs/verify.md).

## Building the core yourself (optional)

If you'd rather not use the prebuilt core, install Rust (https://rustup.rs) and run
`apps/ios/scripts/build-rust.sh` from a clone of the repository. Then run
`xcodegen generate` in `apps/ios` (install with `brew install xcodegen`).

## Troubleshooting

| Message | Fix |
|---|---|
| "Signing for FluidBudgeting requires a development team" | `FB_TEAM` in `Signing.xcconfig` is empty or wrong. |
| "Failed to register bundle identifier" | Someone already uses that id. Change `FB_BUNDLE_ID`. |
| "Untrusted Developer" on the phone | Step 3.4 above. |
| "The maximum number of apps for free development profiles has been reached" | Free Apple IDs can have 3 sideloaded apps at a time. Remove one. |
| The app stopped opening after a week | Free signing expired. Press Run again. |

TestFlight and the App Store are coming soon.
