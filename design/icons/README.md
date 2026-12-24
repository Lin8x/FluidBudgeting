# Icons

The sources of every FluidBudgeting icon. `scripts/icons.sh` exports all sizes and formats from here;
nothing is resized or edited by hand. Change a source, run the script, and commit both.
`scripts/icons.sh --check` (part of `scripts/lint.sh`) fails when the exports are out of date.

| Source | What it is |
|---|---|
| `app/wallet.svg` | The app icon's object, layered (`back`, `card-back`, `card-front`, `pocket`, `strap`, `clasp`) |
| `app/wallet-small.svg` | The same wallet for 32 px and below, without fine detail |
| `app/wallet-mono.svg` | One color: Android themed icons, tinted iOS icons, the Linux symbolic icon |
| `variants.json` | The icons people can choose in Settings, as background colors around the wallet |
| `avatars/`, `empty/` | Built-in avatars and empty-state pictures, in the same light |
| `glyphs/` | Flat toolbar glyphs: [Material Symbols](https://github.com/google/material-design-icons) (Apache-2.0) for Android, [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) (MIT) for Windows |

## The look (shared by all Fluid apps)

* Canvas 1024 px. The icon is an 824 px rounded square with continuous corners (radius 185.4),
  centered, with a soft shadow below and a thin light edge on top. The script draws this frame.
* One front-facing object, lit from the top, with a soft drop shadow (`#07122b`, 34%, 20 px down).
* No text. TV, store and social banners do carry the app's name, because those stores ask for it.
* No water, waves or drops.

## What gets exported

| Platform | Files |
|---|---|
| Web and PWA | `web/public/icons/`, `web/public/favicon.ico` (favicon, standard, maskable, Apple touch) |
| Windows | `icon.ico` (16 to 256 px) and the `Square*Logo`, wide and store tiles, in `apps/desktop/src-tauri/icons/` |
| macOS | `icon.icns` (16 to 512 px, each at 1x and 2x) |
| Linux | `packaging/linux/icons/hicolor/` (16 to 512 px, SVG, symbolic) |
| Android | `apps/desktop/src-tauri/icons/android/` (adaptive, monochrome, round, one set per choice, TV banner) |
| iPhone, iPad | `Assets.xcassets` (light, dark, tinted, one alternate per choice) |
| Stores, README | `fastlane/metadata/`, `docs/images/logo.*`, `docs/images/social-preview.png` |

To add a choice: add it to `variants.json`, run the script, then add it to `web/src/lib/appicon.ts`,
`apps/desktop/src-tauri/src/appicon.rs`, `NativePlugin.kt` (`ICONS`), `scripts/android-icons.sh`,
`AppIcon.swift` and the `appIcon.*` text in `web/src/locales/en.json`.
