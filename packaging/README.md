# Packaging

Templates for every store and package manager. `@VERSION@` and `@SHA256:<asset>@` are filled in
by `scripts/render-manifests.sh` from a release's `SHA256SUMS`, and CI publishes the results
(see `.github/workflows/release.yml`). Never edit hashes by hand.

| Path | Channel | Published to |
|---|---|---|
| `linux/` | desktop entry + AppStream metainfo | shared by every Linux package |
| `flatpak/` | Flatpak / Flathub | `flathub/io.github.lin8x.fluidbudgeting` (PR) and the `.flatpak` bundle on releases |
| `snap/` | Snap Store | `snapcraft upload` (needs `SNAPCRAFT_STORE_CREDENTIALS`) |
| `aur/fluidbudgeting-bin/` | Arch User Repository | `aur.archlinux.org/fluidbudgeting-bin.git` (needs `AUR_SSH_KEY`) |
| `rpm/` | Fedora COPR and openSUSE OBS | `copr-cli build lin8x/fluidbudgeting`, `osc` (needs `COPR_*`, `OBS_*`) |
| `../flake.nix` | Nix / NixOS | this repository (`nix run github:Lin8x/FluidBudgeting`) |
| `homebrew/` | Homebrew cask | `Lin8x/homebrew-tap` (needs `TAP_TOKEN`) |
| `winget/` | winget | PR to `microsoft/winget-pkgs` (needs `WINGET_TOKEN`) |
| `scoop/` | Scoop | `Lin8x/scoop-bucket` and this folder (`scoop bucket add lin8x https://github.com/Lin8x/FluidBudgeting`) |
| `chocolatey/` | Chocolatey | `choco push` (needs `CHOCO_API_KEY`) |
| `fdroid/` + `../fastlane/` | F-Droid | metadata for `fdroiddata` (reproducible build from tag) |
| `obtainium/` | Obtainium | one-tap import link in the README |

Every channel is optional: a missing secret skips that publish step instead of failing the release.
