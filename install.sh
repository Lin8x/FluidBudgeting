#!/bin/sh
# FluidBudgeting installer for Linux and macOS. Per-user, no sudo, safe to run again.
#
#   curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.sh | sh
#   sh install.sh --version 1.2.3      # a specific version
#   sh install.sh --uninstall          # remove the app (your encrypted data stays unless --purge)
#
# Every download is checked against SHA256SUMS, and SHA256SUMS is checked against the
# FluidBudgeting release key (OpenPGP) before anything is installed.
set -eu

REPO="Lin8x/FluidBudgeting"
FINGERPRINT="2D116D8599BEB88E4362DDCF90E9B8EB04331FA9"   # filled in by scripts/make-signing-keys.sh
APP_ID="io.github.lin8x.fluidbudgeting"

version=""
uninstall=0
purge=0
skip_sig=0
while [ $# -gt 0 ]; do
  case "$1" in
    --version) version="${2#v}"; shift 2 ;;
    --uninstall) uninstall=1; shift ;;
    --purge) uninstall=1; purge=1; shift ;;
    --insecure-skip-signature) skip_sig=1; shift ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

say() { printf '\033[1m%s\033[0m\n' "$*"; }
die() { printf 'Error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "$1 is required"; }

os="$(uname -s)"
arch="$(uname -m)"
case "$arch" in x86_64|amd64) arch=x86_64 ;; aarch64|arm64) arch=aarch64 ;; *) die "Unsupported CPU: $arch" ;; esac

data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
bin_dir="$HOME/.local/bin"
if [ "$os" = Darwin ]; then
  app_dir="$HOME/Applications/FluidBudgeting.app"
  user_data="$HOME/Library/Application Support/$APP_ID"
else
  app_dir="$data_home/fluidbudgeting"
  user_data="$data_home/$APP_ID"
fi

if [ "$uninstall" = 1 ]; then
  rm -rf "$app_dir" "$bin_dir/fluidbudgeting" \
    "$data_home/applications/$APP_ID.desktop" \
    "$data_home"/icons/hicolor/*/apps/"$APP_ID.png" "$data_home"/icons/hicolor/*/apps/"$APP_ID"*.svg
  if [ "$purge" = 1 ]; then
    rm -rf "$user_data"
    say "FluidBudgeting and its data were removed."
  else
    say "FluidBudgeting was removed. Your encrypted data is still in $user_data (use --purge to delete it)."
  fi
  exit 0
fi

need curl
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | sed -n 's/.*"tag_name": *"v\{0,1\}\([^"]*\)".*/\1/p' | head -n1)"
  [ -n "$version" ] || die "Couldn't find the latest release"
fi

marker="$app_dir/.version"
[ "$os" = Darwin ] && marker="$app_dir/Contents/.fb-version"
if [ -f "$marker" ] && [ "$(cat "$marker")" = "$version" ]; then
  say "FluidBudgeting $version is already installed."
  exit 0
fi

if [ "$os" = Darwin ]; then asset="FluidBudgeting-macos-universal.dmg"
elif [ "$os" = Linux ]; then asset="FluidBudgeting-linux-$arch.tar.gz"
else die "Unsupported system: $os (on Windows use install.ps1)"; fi

base="https://github.com/$REPO/releases/download/v$version"
say "Downloading FluidBudgeting $version..."
curl -fL --proto '=https' --tlsv1.2 -o "$tmp/$asset" "$base/$asset"
curl -fsSL --proto '=https' -o "$tmp/SHA256SUMS" "$base/SHA256SUMS"
curl -fsSL --proto '=https' -o "$tmp/SHA256SUMS.asc" "$base/SHA256SUMS.asc"

# 1. The checksum list must be signed by the release key.
if [ "$skip_sig" = 1 ]; then
  say "Warning: skipping the signature check (--insecure-skip-signature)."
elif [ "$FINGERPRINT" = "PENDING-KEY-GENERATION" ]; then
  say "Warning: this copy of install.sh has no release key yet; checking SHA-256 only."
else
  command -v gpg >/dev/null 2>&1 || die "gpg is needed to verify the download (install gnupg, or pass --insecure-skip-signature)"
  export GNUPGHOME="$tmp/gnupg"
  mkdir -m 700 "$GNUPGHOME"
  curl -fsSL "https://keys.openpgp.org/vks/v1/by-fingerprint/$FINGERPRINT" -o "$tmp/key.asc" \
    || curl -fsSL "https://raw.githubusercontent.com/$REPO/main/docs/release-key.asc" -o "$tmp/key.asc"
  gpg --batch --quiet --import "$tmp/key.asc" 2>/dev/null
  gpg --batch --with-colons --fingerprint 2>/dev/null | grep -q "^fpr:::::::::$FINGERPRINT:" || die "The downloaded key doesn't match the release fingerprint"
  gpg --batch --status-fd 1 --verify "$tmp/SHA256SUMS.asc" "$tmp/SHA256SUMS" 2>/dev/null | grep -q "VALIDSIG $FINGERPRINT" \
    || die "SHA256SUMS is not signed by the FluidBudgeting release key. Nothing was installed."
  say "Signature OK."
fi

# 2. The file must match its line in the signed list.
want="$(grep " \*\{0,1\}$asset\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)"
[ -n "$want" ] || die "$asset is not listed in SHA256SUMS"
if command -v sha256sum >/dev/null 2>&1; then got="$(sha256sum "$tmp/$asset" | cut -d' ' -f1)"; else got="$(shasum -a 256 "$tmp/$asset" | cut -d' ' -f1)"; fi
[ "$want" = "$got" ] || die "Checksum mismatch for $asset. Nothing was installed."
say "Checksum OK."

if [ "$os" = Darwin ]; then
  mnt="$tmp/mnt"
  mkdir -p "$mnt" "$HOME/Applications"
  hdiutil attach -nobrowse -quiet -mountpoint "$mnt" "$tmp/$asset"
  rm -rf "$app_dir.new"
  cp -R "$mnt/FluidBudgeting.app" "$app_dir.new"
  hdiutil detach -quiet "$mnt"
  # Not notarized yet: clear quarantine so Gatekeeper allows the first launch.
  xattr -dr com.apple.quarantine "$app_dir.new" 2>/dev/null || true
  rm -rf "$app_dir" && mv "$app_dir.new" "$app_dir"
  echo "$version" > "$marker"
  say "Installed to $app_dir"
else
  tar -xzf "$tmp/$asset" -C "$tmp"
  rm -rf "$app_dir.new"
  mv "$tmp/FluidBudgeting" "$app_dir.new"
  rm -rf "$app_dir" && mv "$app_dir.new" "$app_dir"
  echo "$version" > "$app_dir/.version"
  # The verified tarball carries install.sh, so in-app updates re-run a signed copy.
  mkdir -p "$bin_dir" "$data_home/applications" "$data_home/icons/hicolor/256x256/apps"
  ln -sf "$app_dir/fluidbudgeting" "$bin_dir/fluidbudgeting"
  sed "s|^Exec=.*|Exec=$app_dir/fluidbudgeting %U|" "$app_dir/$APP_ID.desktop" > "$data_home/applications/$APP_ID.desktop"
  cp "$app_dir/icon.png" "$data_home/icons/hicolor/256x256/apps/$APP_ID.png"
  # Every size, plus the SVG and one-color versions (releases before 0.11 only had the one above).
  if [ -d "$app_dir/icons/hicolor" ]; then cp -R "$app_dir/icons/hicolor" "$data_home/icons/"; fi
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$data_home/applications" 2>/dev/null || true
  say "Installed to $app_dir"
  case ":$PATH:" in *":$bin_dir:"*) ;; *) echo "Add $bin_dir to your PATH to run 'fluidbudgeting' from a terminal." ;; esac
  if command -v ldconfig >/dev/null 2>&1 && ! ldconfig -p 2>/dev/null | grep -q libwebkit2gtk-4.1; then
    echo "FluidBudgeting needs WebKitGTK 4.1. Install it with your package manager, for example:"
    echo "  Debian/Ubuntu: sudo apt install libwebkit2gtk-4.1-0    Fedora: sudo dnf install webkit2gtk4.1"
  fi
fi
say "FluidBudgeting $version is ready. Updates: open Settings > Updates in the app, or run this script again."
