#!/usr/bin/env bash
# Verify downloaded release files: SHA256SUMS must be signed by the release key, and every
# file you have must match it. Run in the folder with your downloads:
#   scripts/verify.sh [folder]
source "$(dirname "$0")/lib.sh"
dir="${1:-.}"
fpr="$(sed -n 's/.*RELEASE_KEY_FINGERPRINT = "\(.*\)".*/\1/p' web/src/lib/release.ts)"
[ "$fpr" != PENDING-KEY-GENERATION ] || die "This checkout has no release key yet"
cd "$dir" || exit 1
[ -f SHA256SUMS ] && [ -f SHA256SUMS.asc ] || die "Download SHA256SUMS and SHA256SUMS.asc from the release too"
GNUPGHOME="$(mktemp -d)"; export GNUPGHOME; trap 'rm -rf "$GNUPGHOME"' EXIT
gpg --batch --quiet --import "$ROOT/docs/release-key.asc" 2>/dev/null
gpg --batch --status-fd 1 --verify SHA256SUMS.asc SHA256SUMS 2>/dev/null | grep -q "VALIDSIG $fpr" || die "SHA256SUMS is NOT signed by the FluidBudgeting release key"
echo "Signature: good (key $fpr)"
if have sha256sum; then sha256sum --check --ignore-missing SHA256SUMS; else shasum -a 256 --check --ignore-missing SHA256SUMS; fi
