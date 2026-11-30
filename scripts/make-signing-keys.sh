#!/usr/bin/env bash
# Create every FluidBudgeting signing key ON YOUR OWN MACHINE, store the private halves as
# GitHub Actions secrets, and write one encrypted offline backup. Run it once, from the repo:
#
#   scripts/make-signing-keys.sh
#
# What it makes:
#   1. OpenPGP release key (Ed25519) "FluidBudgeting Releases <lin8x.github@gmail.com>",
#      plus its revocation certificate. Signs SHA256SUMS on every release.
#   2. Android keystore (RSA 4096) that signs FluidBudgeting.apk.
#   3. Tauri updater key (minisign) that signs desktop update bundles.
#
# Where the private keys go: GitHub secrets and the encrypted backup. Nowhere else.
# Nothing secret is printed or logged; random CI passphrases go straight into `gh secret set`.
# You type the backup passphrase yourself when gpg asks; it's never stored or shown.
#
# Needs: gpg 2.2+, gh (logged in with access to the repo), keytool (any JDK 17+), node/npx.
set -euo pipefail
umask 077

REPO="${FB_REPO:-Lin8x/FluidBudgeting}"
UID_STR="FluidBudgeting Releases <lin8x.github@gmail.com>"
BACKUP_DIR="$HOME/Lin8x-signing-backup/fluidbudgeting"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

say() { printf '\n\033[1m==> %s\033[0m\n' "$*"; }
die() { printf 'Error: %s\n' "$*" >&2; exit 1; }
for t in gpg gh keytool npx openssl; do command -v "$t" >/dev/null || die "$t is required (see the header of this script)"; done
gh auth status >/dev/null 2>&1 || die "Run 'gh auth login' first"
gh repo view "$REPO" >/dev/null 2>&1 || die "gh can't see $REPO"
case "$BACKUP_DIR" in "$root"*) die "The backup must be outside the repository";; esac

if [ "${1:-}" != "--force" ] && ! grep -q "PENDING-KEY-GENERATION" web/src/lib/release.ts; then
  die "Keys already exist for this repo (release.ts has a fingerprint). Use --force to replace them."
fi

# Everything secret lives in a private temp dir that's wiped on exit.
work="$(mktemp -d)"
cleanup() {
  if command -v shred >/dev/null; then find "$work" -type f -exec shred -u {} + 2>/dev/null || true; fi
  rm -rf "$work"
  gpgconf --homedir "$work/gnupg" --kill gpg-agent 2>/dev/null || true
}
trap cleanup EXIT INT TERM
export GNUPGHOME="$work/gnupg"
mkdir -p "$GNUPGHOME" "$work/backup"
GPG_TTY="$(tty)"; export GPG_TTY   # so gpg can ask for the backup passphrase in this terminal

rand() { openssl rand -base64 48 | tr -d '\n/+=' | cut -c1-40 | tr -d '\n'; }
secret() { # name, file: sends the file's contents to GitHub without echoing them
  gh secret set "$1" --repo "$REPO" < "$2" >/dev/null && echo "  stored secret $1"
}

# ---------- 1. OpenPGP release key ----------
say "Creating the OpenPGP release key"
rand > "$work/backup/gpg-passphrase.txt"
gpg --batch --pinentry-mode loopback --passphrase-file "$work/backup/gpg-passphrase.txt" \
  --quick-gen-key "$UID_STR" ed25519 cert,sign 5y 2>/dev/null
fpr="$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {print $10; exit}')"
[ -n "$fpr" ] || die "Key generation failed"
echo "  fingerprint $fpr"
gpg --batch --armor --export "$fpr" > "$work/release-key.asc"
gpg --batch --pinentry-mode loopback --passphrase-file "$work/backup/gpg-passphrase.txt" \
  --armor --export-secret-keys "$fpr" > "$work/backup/gpg-release-private.asc"
cp "$GNUPGHOME/openpgp-revocs.d/$fpr.rev" "$work/backup/gpg-revocation-certificate.rev"
cp "$work/release-key.asc" "$work/backup/gpg-release-public.asc"

# ---------- 2. Android keystore ----------
say "Creating the Android signing keystore"
rand > "$work/backup/android-keystore-password.txt"
keytool -genkeypair -v -storetype PKCS12 -keystore "$work/backup/fluidbudgeting-release.p12" \
  -alias fluidbudgeting -keyalg RSA -keysize 4096 -validity 10950 \
  -dname "CN=FluidBudgeting, O=Lin8x" \
  -storepass:file "$work/backup/android-keystore-password.txt" >/dev/null 2>&1
apk_sha="$(keytool -list -v -keystore "$work/backup/fluidbudgeting-release.p12" -alias fluidbudgeting \
  -storepass:file "$work/backup/android-keystore-password.txt" 2>/dev/null | awk '/SHA256:/ {print $2; exit}' | tr -d ':' | tr 'A-F' 'a-f')"
[ ${#apk_sha} -eq 64 ] || die "Couldn't read the keystore certificate"
echo "  APK certificate SHA-256 $apk_sha"
base64 < "$work/backup/fluidbudgeting-release.p12" | tr -d '\n' > "$work/keystore.b64"
printf 'fluidbudgeting' > "$work/alias.txt"

# ---------- 3. Tauri updater key ----------
say "Creating the desktop updater key"
rand > "$work/backup/tauri-updater-password.txt"
npx --yes @tauri-apps/cli@2 signer generate --ci -w "$work/backup/tauri-updater.key" \
  -p "$(cat "$work/backup/tauri-updater-password.txt")" >/dev/null 2>&1
[ -s "$work/backup/tauri-updater.key.pub" ] || die "Updater key generation failed"
updater_pub="$(cat "$work/backup/tauri-updater.key.pub")"

# ---------- 4. GitHub secrets ----------
say "Storing private keys as GitHub Actions secrets in $REPO"
secret GPG_PRIVATE_KEY "$work/backup/gpg-release-private.asc"
secret GPG_PASSPHRASE "$work/backup/gpg-passphrase.txt"
printf '%s' "$fpr" > "$work/fpr.txt"; secret GPG_FINGERPRINT "$work/fpr.txt"
secret ANDROID_KEYSTORE_B64 "$work/keystore.b64"
secret ANDROID_KEYSTORE_PASSWORD "$work/backup/android-keystore-password.txt"
secret ANDROID_KEY_PASSWORD "$work/backup/android-keystore-password.txt"
secret ANDROID_KEY_ALIAS "$work/alias.txt"
secret TAURI_SIGNING_PRIVATE_KEY "$work/backup/tauri-updater.key"
secret TAURI_SIGNING_PRIVATE_KEY_PASSWORD "$work/backup/tauri-updater-password.txt"

# ---------- 5. Encrypted offline backup ----------
say "Writing the encrypted offline backup"
cat > "$work/backup/README.txt" <<TXT
FluidBudgeting signing keys, created $(date -u +%Y-%m-%dT%H:%M:%SZ)
OpenPGP fingerprint: $fpr
APK certificate SHA-256: $apk_sha

gpg-release-private.asc        OpenPGP release key (passphrase in gpg-passphrase.txt)
gpg-revocation-certificate.rev Publish this only if the key is lost or stolen:
                               gpg --import gpg-revocation-certificate.rev, then
                               gpg --keyserver hkps://keys.openpgp.org --send-keys $fpr
fluidbudgeting-release.p12     Android keystore, alias "fluidbudgeting" (password in android-keystore-password.txt)
tauri-updater.key              Desktop updater key (password in tauri-updater-password.txt)

To restore into GitHub, run scripts/restore-signing-secrets.sh with this archive.
TXT
mkdir -p "$BACKUP_DIR"
chmod 700 "$HOME/Lin8x-signing-backup" "$BACKUP_DIR"
out="$BACKUP_DIR/fluidbudgeting-signing-keys-$(date +%Y%m%d-%H%M%S).tar.gpg"
echo "  gpg will now ask you to choose a backup passphrase (twice). Use a long one and store it"
echo "  somewhere safe, like a password manager. Without it this backup can't be opened."
tar -C "$work" -cf - backup | gpg --symmetric --no-symkey-cache --cipher-algo AES256 \
  --s2k-mode 3 --s2k-digest-algo SHA512 --s2k-count 65011712 --pinentry-mode ask -o "$out"
chmod 600 "$out"
gpg --no-symkey-cache --pinentry-mode ask --decrypt "$out" 2>/dev/null | tar -tf - >/dev/null \
  && echo "  backup opens with the passphrase you typed" || die "Couldn't read the backup back. Run again."

# ---------- 6. Public parts into the repo ----------
say "Writing the public key and fingerprints into the repository"
cp "$work/release-key.asc" docs/release-key.asc
cp "$work/release-key.asc" apps/desktop/src-tauri/release-key.asc
printf '%s\n' "$apk_sha" > apps/desktop/src-tauri/apk-cert-sha256.txt
pretty="$(echo "$fpr" | sed 's/.\{4\}/& /g;s/ $//')"
sed -i.bak "s/RELEASE_KEY_FINGERPRINT = \"[^\"]*\"/RELEASE_KEY_FINGERPRINT = \"$fpr\"/; s/APK_CERT_SHA256 = \"[^\"]*\"/APK_CERT_SHA256 = \"$apk_sha\"/" web/src/lib/release.ts
sed -i.bak "s/keyFingerprint = \"[^\"]*\"/keyFingerprint = \"$fpr\"/" apps/ios/FluidBudgeting/Sources/Release.swift
sed -i.bak "s/^FINGERPRINT=\"[^\"]*\"/FINGERPRINT=\"$fpr\"/" install.sh
sed -i.bak "s/^\$Fingerprint = \"[^\"]*\"/\$Fingerprint = \"$fpr\"/" install.ps1
node -e '
  const fs = require("fs"), p = "apps/desktop/src-tauri/tauri.conf.json";
  const t = fs.readFileSync(p, "utf8").replace(/"pubkey": "[^"]*"/, () => `"pubkey": ${JSON.stringify(process.argv[1])}`);
  JSON.parse(t);
  fs.writeFileSync(p, t);' "$updater_pub"
for f in docs/verify.md SECURITY.md README.md; do
  [ -f "$f" ] && sed -i.bak "s/PENDING-KEY-GENERATION-PRETTY/$pretty/g; s/PENDING-KEY-GENERATION-APK/$apk_sha/g; s/PENDING-KEY-GENERATION/$fpr/g" "$f"
done
find . -name '*.bak' -not -path './node_modules/*' -not -path './target/*' -delete

# ---------- 7. Publish the public key ----------
say "Uploading the public key to keys.openpgp.org"
if gpg --batch --keyserver hkps://keys.openpgp.org --send-keys "$fpr" 2>/dev/null; then
  echo "  done. keys.openpgp.org emails lin8x.github@gmail.com a link: click it so people can find the key by email."
else
  echo "  upload failed; later run: curl -T docs/release-key.asc https://keys.openpgp.org"
fi

say "Finished"
cat <<TXT
  OpenPGP fingerprint : $pretty
  APK certificate     : $apk_sha
  Offline backup      : $out
  GitHub secrets      : GPG_PRIVATE_KEY, GPG_PASSPHRASE, GPG_FINGERPRINT, ANDROID_KEYSTORE_B64,
                        ANDROID_KEYSTORE_PASSWORD, ANDROID_KEY_PASSWORD, ANDROID_KEY_ALIAS,
                        TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD

  Next: review 'git diff' (only public keys and fingerprints changed), then commit it.
  Keep the backup file and its passphrase in two separate safe places.
TXT
