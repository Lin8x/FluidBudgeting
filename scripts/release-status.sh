#!/usr/bin/env bash
# Where is a release? Shows the release workflow's jobs for a tag and whether the GitHub
# release is live, with its link.
#
#   scripts/release-status.sh [v1.2.3]          (default: the newest v* tag)
#   --wait   keep checking (every 30 s, up to 90 minutes) until the release is live or fails
source "$(dirname "$0")/lib.sh"
tag=""; wait=0
for a in "$@"; do case "$a" in --wait) wait=1 ;; -*) die "unknown option $a" ;; *) tag="$a" ;; esac; done
[ -n "$tag" ] || tag="$(git tag -l 'v*' --sort=-v:refname | head -1)"
[ -n "$tag" ] || die "No release tags yet. Make one with scripts/release.sh"
repo="$(git remote get-url origin | sed -E 's#^(git@|ssh://git@|https://)github\.com[:/]##; s#\.git$##')"

api() {  # GET a GitHub REST path; gh when signed in, else anonymous curl
  if have gh && gh auth status >/dev/null 2>&1; then gh api "$1" 2>/dev/null
  else curl -fsSL -H 'Accept: application/vnd.github+json' "https://api.github.com/$1" 2>/dev/null; fi
}

check() {  # prints the jobs; returns 0 live, 1 failed with no release, 2 still going
  local release run jobs
  release="$(api "repos/$repo/releases/tags/$tag" || true)"
  run="$(api "repos/$repo/actions/workflows/release.yml/runs?per_page=30" | node -e '
    const tag = process.argv[1];
    const runs = (JSON.parse(require("fs").readFileSync(0, "utf8")).workflow_runs || []).filter(r => r.head_branch === tag);
    if (runs.length) console.log(runs.sort((a, b) => b.id - a.id)[0].id);
  ' "$tag" 2>/dev/null || true)"
  if [ -n "$run" ]; then
    jobs="$(api "repos/$repo/actions/runs/$run/jobs?per_page=100" || true)"
    [ -n "$jobs" ] || jobs='{}' 
    node -e '
      const jobs = (JSON.parse(require("fs").readFileSync(0, "utf8") || "{}").jobs || []);
      const mark = (j) => j.status !== "completed" ? "…" : j.conclusion === "success" ? "✓" : j.conclusion === "skipped" ? "–" : "✗";
      for (const j of jobs) console.log(`   ${mark(j)} ${j.name}${j.status === "completed" && !["success", "skipped"].includes(j.conclusion) ? " (" + j.conclusion + ")" : ""}`);
    ' <<< "$jobs"
  else
    echo "   (the release workflow for $tag hasn't started yet)"
  fi
  if [ -n "$release" ] && node -e 'const r = JSON.parse(require("fs").readFileSync(0, "utf8")); process.exit(r.draft ? 1 : 0)' <<< "$release"; then
    local n; n="$(node -e 'console.log((JSON.parse(require("fs").readFileSync(0, "utf8")).assets || []).length)' <<< "$release")"
    say "$tag is live with $n files: https://github.com/$repo/releases/tag/$tag"
    return 0
  fi
  if [ -n "$run" ] && [ "$(api "repos/$repo/actions/runs/$run" | node -e 'const r = JSON.parse(require("fs").readFileSync(0, "utf8")); console.log(r.status)')" = completed ]; then
    warn "The release workflow finished without publishing $tag. Open https://github.com/$repo/actions/runs/$run, then re-run the failed jobs."
    return 1
  fi
  return 2
}

if [ $wait = 0 ]; then
  check; rc=$?
  [ $rc = 2 ] && say "$tag is still building: https://github.com/$repo/actions/workflows/release.yml"
  exit $(( rc == 1 ))
fi
say "Watching the $tag release build (Ctrl-C stops watching; the build keeps going)"
for _ in $(seq 180); do
  out="$(check)"; rc=$?
  [ $rc != 2 ] && { printf '%s\n' "$out"; exit $(( rc == 1 )); }
  sleep 30
done
printf '%s\n' "$out"
warn "Still building after 90 minutes. Check https://github.com/$repo/actions/workflows/release.yml"
