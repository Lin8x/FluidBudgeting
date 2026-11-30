#!/usr/bin/env bash
# Put the signing keys from the encrypted offline backup back into GitHub secrets
# (for a new repository, or after secrets were deleted). Nothing is written to disk unencrypted
# outside a private temp dir that's wiped on exit.
#
#   scripts/restore-signing-secrets.sh ~/Lin8x-signing-backup/fluidbudgeting/fluidbudgeting-signing-keys-*.tar.gpg
set -euo pipefail
umask 077
REPO="${FB_REPO:-Lin8x/FluidBudgeting}"
archive="${1:?path to the .tar.gpg backup}"
work="$(mktemp -d)"
trap 'find "$work" -type f -exec shred -u {} + 2>/dev/null || true; rm -rf "$work"' EXIT INT TERM
GPG_TTY="$(tty)"; export GPG_TTY
gpg --no-symkey-cache --pinentry-mode ask --decrypt "$archive" | tar -C "$work" -xf -
b="$work/backup"
set_secret() { gh secret set "$1" --repo "$REPO" < "$2" >/dev/null && echo "restored $1"; }
set_secret GPG_PRIVATE_KEY "$b/gpg-release-private.asc"
set_secret GPG_PASSPHRASE "$b/gpg-passphrase.txt"
GNUPGHOME="$work/g" && mkdir -p "$GNUPGHOME" && export GNUPGHOME
gpg --batch --import "$b/gpg-release-public.asc" 2>/dev/null
gpg --batch --with-colons --list-keys | awk -F: '/^fpr:/ {printf "%s", $10; exit}' > "$work/fpr"
set_secret GPG_FINGERPRINT "$work/fpr"
base64 < "$b/fluidbudgeting-release.p12" | tr -d '\n' > "$work/ks"
set_secret ANDROID_KEYSTORE_B64 "$work/ks"
set_secret ANDROID_KEYSTORE_PASSWORD "$b/android-keystore-password.txt"
set_secret ANDROID_KEY_PASSWORD "$b/android-keystore-password.txt"
printf 'fluidbudgeting' > "$work/alias" && set_secret ANDROID_KEY_ALIAS "$work/alias"
set_secret TAURI_SIGNING_PRIVATE_KEY "$b/tauri-updater.key"
set_secret TAURI_SIGNING_PRIVATE_KEY_PASSWORD "$b/tauri-updater-password.txt"
echo "All signing secrets restored to $REPO."
