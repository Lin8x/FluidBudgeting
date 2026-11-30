# Packaging

Templates for every store and package manager. `@VERSION@` and `@SHA256:<asset>@` are filled in
by `scripts/render-manifests.sh` from a release's `SHA256SUMS`, and CI publishes the results
(see `.github/workflows/release.yml`). Never edit hashes by hand.

| Path | Channel | Published to |
|---|---|---|
| `linux/` | desktop entry + AppStream metainfo | shared by every Linux package |
| `flatpak/` | Flatpak / Flathub | first submission is a PR to `flathub/flathub`; afterwards Flathub's bot follows releases |
| `snap/` | Snap Store | `snapcraft upload` (needs `SNAPCRAFT_STORE_CREDENTIALS`) |
| `aur/fluidbudgeting-bin/` | Arch User Repository | `aur.archlinux.org/fluidbudgeting-bin.git` (needs `AUR_SSH_KEY`) |
| `rpm/` | Fedora COPR and openSUSE OBS | COPR is automatic (needs `COPR_CONFIG`); OBS: `osc` upload of the rendered spec by hand |
| `../flake.nix` | Nix / NixOS | this repository (`nix run github:Lin8x/FluidBudgeting`) |
| `homebrew/` | Homebrew cask | `Lin8x/homebrew-tap` (needs `TAP_TOKEN`) |
| `winget/` | winget | PR to `microsoft/winget-pkgs` by winget-releaser (needs `WINGET_TOKEN`); these files are the reference copy |
| `scoop/` | Scoop | rendered into `bucket/` in this repo (`scoop bucket add lin8x https://github.com/Lin8x/FluidBudgeting`) |
| `chocolatey/` | Chocolatey | `choco push` (needs `CHOCO_API_KEY`) |
| `fdroid/` + `../fastlane/` | F-Droid | metadata for `fdroiddata` (reproducible build from tag) |
| `obtainium/` | Obtainium | one-tap import link in the README |

Every channel is optional: a missing secret skips that publish step instead of failing the release.
