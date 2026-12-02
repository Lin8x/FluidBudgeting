#!/usr/bin/env bash
# Cut a release in one command. It:
#   1. syncs with origin and waits until CI on that commit is green,
#   2. sets up SSH commit/tag signing with your existing GitHub SSH key if needed,
#   3. bumps the version everywhere and regenerates CHANGELOG.md with git-cliff,
#   4. makes a signed commit and tag and pushes them, which starts the release workflow,
#   5. watches that workflow and tells you when the release is live on the Releases page,
#   6. finishes with scripts/status.sh, so you can see local, main and the release side by side.
#
#   scripts/release.sh [1.2.3 | major | minor | patch]   (default: picked from the commits;
#                                                          the first release uses the current version)
#   --no-wait   don't wait for CI first   --no-push   stop after tagging locally
#   --detach    don't watch the release build after pushing
#   --dry-run   check, pull and show the version it would release; change nothing else
source "$(dirname "$0")/lib.sh"
wait_ci=1; push=1; watch=1; dry=0; want=""
for a in "$@"; do case "$a" in --no-wait) wait_ci=0 ;; --no-push) push=0 ;; --detach) watch=0 ;; --dry-run) dry=1; wait_ci=0 ;; -*) die "unknown option $a" ;; *) want="$a" ;; esac; done
need git node pnpm cargo

# --- 1. Check, sync and wait for green CI -----------------------------------------------------
[ -z "$(git status --porcelain)" ] || { git status --short; die "You have uncommitted changes (above). Commit or stash them, then run this again."; }
branch="$(git rev-parse --abbrev-ref HEAD)"
[ "$branch" = main ] || die "Releases are cut from main, and you are on '$branch'. Run: git switch main, then run this again."
say "Pulling the latest main (fast-forward only)"
if ! out="$(git pull --ff-only --quiet origin main 2>&1)"; then
  printf '%s\n' "$out" >&2
  die "Couldn't fast-forward your main to origin/main, so nothing was changed. Usually this means your main and GitHub's main have different commits (diverged history). Look with: git log --oneline --graph main origin/main. Then rebase or merge them yourself and run this again. This script never merges, resets or force-pushes."
fi
if [ $dry = 0 ]; then git push --quiet origin main 2>/dev/null || true; fi
repo="$(git remote get-url origin | sed -E 's#^(git@|ssh://git@|https://)github\.com[:/]##; s#\.git$##')"
sha="$(git rev-parse HEAD)"

ci_status() {  # prints: success | failure | pending | none
  local json
  if have gh && gh auth status >/dev/null 2>&1; then
    json="$(gh api "repos/$repo/actions/runs?head_sha=$sha&per_page=50" 2>/dev/null)" || json=""
  fi
  [ -n "${json:-}" ] || json="$(curl -fsSL -H 'Accept: application/vnd.github+json' "https://api.github.com/repos/$repo/actions/runs?head_sha=$sha&per_page=50" 2>/dev/null)" || { echo none; return; }
  node -e '
    const runs = (JSON.parse(require("fs").readFileSync(0, "utf8")).workflow_runs || []).filter(r => r.name === "CI");
    if (!runs.length) { console.log("none"); process.exit(); }
    const r = runs.sort((a, b) => b.run_attempt - a.run_attempt || b.id - a.id)[0];
    console.log(r.status !== "completed" ? "pending" : r.conclusion === "success" ? "success" : "failure");
  ' <<< "$json"
}
if [ $wait_ci = 1 ]; then
  say "Waiting for CI on ${sha:0:7} (Ctrl-C to stop; --no-wait to skip)"
  for i in $(seq 1 120); do
    s="$(ci_status)"
    case "$s" in
      success) say "CI is green"; break ;;
      failure) die "CI failed on ${sha:0:7}: https://github.com/$repo/actions?query=branch%3Amain. Fix it, then run this again." ;;
      none) [ "$i" -gt 6 ] && { warn "No CI run found for ${sha:0:7}; continuing."; break; } ;;
    esac
    [ "$i" = 120 ] && die "CI is still running after an hour. Run this again later."
    printf '.'; sleep 30
  done
  echo
fi

# --- 2. SSH signing --------------------------------------------------------------------------
setup_signing() {
signing_key="$(git config --get user.signingkey || true)"
signing_key="${signing_key/#\~/$HOME}"
if [ "$(git config --get gpg.format)" != ssh ] || [ -z "$signing_key" ] || { [[ "$signing_key" == /* ]] && [ ! -f "$signing_key" ]; }; then
  signing_key=""
  for k in "$HOME"/.ssh/id_ed25519.pub "$HOME"/.ssh/id_ecdsa.pub "$HOME"/.ssh/id_rsa.pub "$HOME"/.ssh/*.pub; do
    [ -f "$k" ] && { signing_key="$k"; break; }
  done
  [ -n "$signing_key" ] || die "No SSH key found in ~/.ssh. Create one with: ssh-keygen -t ed25519"
  say "Signing with $signing_key"
  git config gpg.format ssh
  git config user.signingkey "$signing_key"
fi
git config commit.gpgsign true
git config tag.gpgsign true
# Let `git tag -v` check our own signatures (kept inside .git, never committed).
if [ -z "$(git config --get gpg.ssh.allowedSignersFile)" ] && [ -f "$signing_key" ]; then
  printf '%s %s\n' "$(git config --get user.email || echo release)" "$(cat "$signing_key")" > "$ROOT/.git/allowed_signers"
  git config gpg.ssh.allowedSignersFile "$ROOT/.git/allowed_signers"
fi
# GitHub shows "Verified" only if the key is also registered as a *signing* key (separate from auth keys).
if [ -f "$signing_key" ]; then
  pub="$(awk '{print $2}' "$signing_key")"
  if have gh && gh auth status >/dev/null 2>&1; then
    if ! gh api user/ssh_signing_keys --paginate -q '.[].key' 2>/dev/null | grep -qF "$pub"; then
      gh ssh-key add "$signing_key" --type signing --title "$(hostname) signing" >/dev/null 2>&1 \
        && say "Registered your SSH key as a GitHub signing key" \
        || warn "Couldn't register the signing key on GitHub (optional; tags still work). Add it as a Signing Key at https://github.com/settings/ssh/new"
    fi
  else
    warn "To show tags as Verified on GitHub, add $signing_key as a Signing Key once at https://github.com/settings/ssh/new (optional)."
  fi
fi

}
[ $dry = 1 ] || setup_signing

# --- 3. Version and changelog ----------------------------------------------------------------
cliff() { if have git-cliff; then git-cliff "$@"; else npx --yes git-cliff@2 "$@"; fi; }
if [ -z "$want" ] && [ -z "$(git tag -l 'v*')" ]; then
  next="$VERSION"   # first release ships the version already in Cargo.toml
else
  next="${want:-$(cliff --bumped-version 2>/dev/null | sed 's/^v//')}"
fi
case "$next" in major|minor|patch)
  IFS=. read -r a b c <<< "${VERSION%%-*}"
  case "$next" in major) next="$((a+1)).0.0" ;; minor) next="$a.$((b+1)).0" ;; patch) next="$a.$b.$((c+1))" ;; esac ;;
esac
[[ "$next" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || die "Bad version: $next"
git rev-parse -q --verify "refs/tags/v$next" >/dev/null && die "Tag v$next already exists. Pass a newer version, e.g. scripts/release.sh patch"
if [ $dry = 1 ]; then
  say "Dry run: would release v$next from ${sha:0:7}. Nothing was changed apart from the pull."
  scripts/status.sh --no-fetch
  exit 0
fi
say "Releasing v$next"
if [ "$next" != "$VERSION" ]; then
  sed -i.bak "/^\[workspace.package\]/,/^\[/ s/^version = \".*\"/version = \"$next\"/" Cargo.toml
  sed -i.bak "s/\"version\": \"$VERSION\"/\"version\": \"$next\"/" web/package.json
  sed -i.bak "s/MARKETING_VERSION: \".*\"/MARKETING_VERSION: \"$next\"/" apps/ios/project.yml
  find . -maxdepth 4 -name '*.bak' -not -path './node_modules/*' -delete
  cargo update -w --offline >/dev/null 2>&1 || cargo update -w >/dev/null
  (cd web && pnpm install --lockfile-only >/dev/null)
fi
cliff --tag "v$next" -o CHANGELOG.md

# --- 4. Signed commit, tag, push -------------------------------------------------------------
git add -A
git diff --cached --quiet || git commit -q -S -m "chore(release): v$next"
git tag -s "v$next" -m "FluidBudgeting v$next"
git tag -v "v$next" >/dev/null 2>&1 && say "Tag signature verified" || warn "Couldn't verify the tag signature locally"
if [ $push = 1 ]; then
  git push --atomic --quiet origin main "v$next"
  say "Pushed v$next. The release builds here: https://github.com/$repo/actions/workflows/release.yml"
  if [ $watch = 1 ]; then
    scripts/release-status.sh "v$next" --wait || exit 1
  else
    say "Check on it any time with: scripts/release-status.sh v$next"
  fi
else
  say "Tagged v$next locally. Push with: git push --atomic origin main v$next"
fi

# --- 6. Where everything stands now -----------------------------------------------------------
echo
scripts/status.sh || warn "scripts/status.sh failed (the release itself is done)"
