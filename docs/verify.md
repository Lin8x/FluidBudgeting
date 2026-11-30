# Verify a download

Every FluidBudgeting release is signed. Check it before you install, especially if you got the
file from somewhere other than the [releases page](https://github.com/Lin8x/FluidBudgeting/releases).

## The release key

| | |
|---|---|
| Name | FluidBudgeting Releases &lt;lin8x.github@gmail.com&gt; |
| Type | OpenPGP, Ed25519 |
| Fingerprint | `2D11 6D85 99BE B88E 4362 DDCF 90E9 B8EB 0433 1FA9` |
| Where to get it | [`docs/release-key.asc`](release-key.asc) in this repository, or [keys.openpgp.org](https://keys.openpgp.org/search?q=lin8x.github%40gmail.com) |

The same fingerprint is shown in the app under **Settings > About**. If the three places don't
match, don't install the file and [report it](../SECURITY.md).

## Check it (Linux and macOS)

Download your file plus `SHA256SUMS` and `SHA256SUMS.asc` from the same release, then:

```sh
curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/docs/release-key.asc | gpg --import
gpg --verify SHA256SUMS.asc SHA256SUMS        # must say: Good signature from "FluidBudgeting Releases"
sha256sum --check --ignore-missing SHA256SUMS # macOS: shasum -a 256 --check --ignore-missing SHA256SUMS
```

Make sure the `Primary key fingerprint` gpg prints is exactly the one above. A "this key is not
certified with a trusted signature" warning is normal; the fingerprint check is what matters.

From a clone of the repository, `scripts/verify.sh ~/Downloads` does all of this.

## Check it (Windows, PowerShell)

Install [Gpg4win](https://gpg4win.org) (`winget install GnuPG.Gpg4win`), then in the download folder:

```powershell
irm https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/docs/release-key.asc | gpg --import
gpg --verify SHA256SUMS.asc SHA256SUMS
$want = (Select-String "FluidBudgeting-windows-x64-setup.exe" SHA256SUMS).Line.Split(" ")[0]
(Get-FileHash FluidBudgeting-windows-x64-setup.exe -Algorithm SHA256).Hash.ToLower() -eq $want   # must print True
```

## Android

The APK signing certificate's SHA-256 is:

```
db7d03783936ff5026b9e68f5959a8797ce23ed213c7263ec34b67ec83cb48a2
```

Check it with `apksigner verify --print-certs FluidBudgeting.apk`, or let
[Obtainium](https://github.com/ImranR98/Obtainium) / [AppVerifier](https://github.com/soupslurpr/AppVerifier)
compare it. The app shows its own certificate under **Settings > About**. F-Droid builds are signed
by F-Droid with a different key, which is expected.

## Docker image

Images are signed with [cosign](https://docs.sigstore.dev) keyless signing from GitHub Actions and
carry an SBOM and build provenance:

```sh
cosign verify ghcr.io/lin8x/fluidbudgeting:latest \
  --certificate-identity-regexp '^https://github.com/Lin8x/FluidBudgeting/\.github/workflows/release\.yml@refs/tags/v' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
gh attestation verify oci://ghcr.io/lin8x/fluidbudgeting:latest --owner Lin8x
```

## Build provenance for every file

```sh
gh attestation verify FluidBudgeting-linux-x86_64.AppImage --owner Lin8x
```

## Commits and tags

Release tags and maintainer commits are SSH-signed and show **Verified** on GitHub.
`git tag -v v1.2.3` checks a tag locally once you add the maintainer's key to
`gpg.ssh.allowedSignersFile`.

## In-app updates

Updates check the same signatures before installing anything:

* Desktop downloads are verified with the updater key (minisign) built into the app, and the app
  also checks `SHA256SUMS` against the release key.
* Android downloads must match `SHA256SUMS` and the APK certificate above.
* Package-manager installs (Homebrew, winget, Scoop, Chocolatey, Snap, Flatpak, AUR, COPR, OBS,
  Nix) update through that package manager, which checks its own hashes.

## If the key is ever compromised

The revocation certificate is kept offline. It would be published to keys.openpgp.org and this
repository, a security advisory would be posted, and a new key would be announced in a release
signed by both keys where possible.
