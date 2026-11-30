#!/usr/bin/env bash
# Cut a release: bump the version everywhere, regenerate CHANGELOG.md with git-cliff, make an
# SSH-signed commit and tag. Pushing the tag starts the release workflow.
#   scripts/release.sh 1.2.3          (or: major | minor | patch, picked from commits if omitted)
source "$(dirname "$0")/lib.sh"
have git-cliff || die "Install git-cliff (cargo install git-cliff)"
[ -z "$(git status --porcelain)" ] || die "Commit or stash your changes first"
[ "$(git config --get gpg.format)" = ssh ] && [ "$(git config --get tag.gpgsign)" = true ] \
  || die "Set up SSH signing first: git config gpg.format ssh; git config user.signingkey ~/.ssh/id_ed25519.pub; git config commit.gpgsign true; git config tag.gpgsign true"
next="${1:-$(git-cliff --bumped-version 2>/dev/null | sed 's/^v//')}"
case "$next" in major|minor|patch)
  IFS=. read -r a b c <<< "$VERSION"
  case "$next" in major) next="$((a+1)).0.0" ;; minor) next="$a.$((b+1)).0" ;; patch) next="$a.$b.$((c+1))" ;; esac ;;
esac
[[ "$next" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || die "Bad version: $next"
say "Releasing $VERSION -> $next"
sed -i.bak "/^\[workspace.package\]/,/^\[/ s/^version = \".*\"/version = \"$next\"/" Cargo.toml
sed -i.bak "s/\"version\": \"$VERSION\"/\"version\": \"$next\"/" web/package.json
sed -i.bak "s/MARKETING_VERSION: \".*\"/MARKETING_VERSION: \"$next\"/" apps/ios/project.yml
find . -name '*.bak' -maxdepth 4 -not -path './node_modules/*' -delete
cargo update -w --offline >/dev/null 2>&1 || cargo update -w >/dev/null
(cd web && pnpm install --lockfile-only >/dev/null)
git-cliff --tag "v$next" -o CHANGELOG.md
git add -A
git commit -S -m "chore(release): v$next"
git tag -s "v$next" -m "FluidBudgeting v$next"
git tag -v "v$next" >/dev/null 2>&1 || warn "Couldn't verify the tag signature locally (set gpg.ssh.allowedSignersFile to check)"
say "Tagged v$next. Push with: git push --follow-tags"
