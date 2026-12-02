#!/usr/bin/env bash
# Where does everything stand? A read-only overview of your local checkout, main on GitHub,
# the latest release, and what is waiting to be released. It changes nothing except
# updating origin/main and tags with `git fetch` (skip that with --no-fetch).
#
#   scripts/status.sh [--json] [--no-fetch]
#   --json       machine-readable output on stdout
#   --no-fetch   don't contact the git remote (GitHub API calls are still tried)
#   --offline    don't contact anything: no fetch and no GitHub API
#
# GitHub is read with `gh` when you're signed in, otherwise with the public API (which only
# shows public data: drafts are visible only when signed in).
source "$(dirname "$0")/lib.sh"
json=0; fetch=1; offline=0
for a in "$@"; do case "$a" in
  --json) json=1 ;; --no-fetch) fetch=0 ;; --offline) fetch=0; offline=1 ;;
  -h | --help) sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  *) die "unknown option $a (try --help)" ;;
esac; done
need git node

fetch_note=""
if [ $fetch = 1 ]; then
  # An explicit refspec so origin/main updates even in clones without a fetch refspec.
  if ! err="$(git fetch --quiet --tags origin '+refs/heads/main:refs/remotes/origin/main' 2>&1)"; then
    fetch_note="git fetch failed: $(printf '%s' "$err" | head -1)"
  fi
fi

gh_ok=0
if [ $offline = 0 ] && have gh && gh auth status >/dev/null 2>&1; then gh_ok=1; fi
cliff=""
have git-cliff && cliff=git-cliff

exec env STATUS_JSON=$json STATUS_FETCH=$fetch STATUS_OFFLINE=$offline STATUS_GH=$gh_ok \
  STATUS_FETCH_NOTE="$fetch_note" STATUS_CLIFF="$cliff" node - <<'JS'
const { execFileSync } = require("child_process");
const env = process.env;
const asJson = env.STATUS_JSON === "1";

// Every file a complete release carries (release.yml builds these; the .asc files are signed
// with the release key). Keep in step with release.yml if packaging changes.
const EXPECTED_ASSETS = [
  "FluidBudgeting.apk",
  "FluidBudgeting.ipa",
  "FluidBudgeting-iOS-Xcode.zip",
  "FluidBudgeting-windows-x64-setup.exe", "FluidBudgeting-windows-x64-setup.exe.sig",
  "FluidBudgeting-windows-x64.msi",
  "FluidBudgeting-windows-x64-portable.zip",
  "FluidBudgeting-macos-universal.dmg",
  "FluidBudgeting-macos-universal.app.tar.gz", "FluidBudgeting-macos-universal.app.tar.gz.sig",
  "FluidBudgeting-linux-x86_64.AppImage", "FluidBudgeting-linux-x86_64.AppImage.sig",
  "FluidBudgeting-linux-aarch64.AppImage", "FluidBudgeting-linux-aarch64.AppImage.sig",
  "FluidBudgeting-linux-x86_64.tar.gz", "FluidBudgeting-linux-aarch64.tar.gz",
  "FluidBudgeting-linux-amd64.deb", "FluidBudgeting-linux-arm64.deb",
  "FluidBudgeting-linux-x86_64.rpm", "FluidBudgeting-linux-aarch64.rpm",
  "FluidBudgeting-web.zip",
  "fluidbudgeting-server-linux-x86_64", "fluidbudgeting-server-linux-aarch64",
  "FluidBudgeting-sbom.spdx.json",
  "latest.json",
  "SHA256SUMS", "SHA256SUMS.asc",
  "SHA256SUMS-binaries", "SHA256SUMS-binaries.asc",
];

const git = (...args) => {
  try { return execFileSync("git", args, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim(); }
  catch { return null; }
};
const versionIn = (toml) => {
  if (!toml) return null;
  const m = toml.match(/^\[workspace\.package\][^[]*?^version\s*=\s*"([^"]+)"/m);
  return m ? m[1] : null;
};
const short = (sha) => (sha ? sha.slice(0, 7) : null);
const cmpVer = (a, b) => {  // semver-ish compare of "1.2.3[-pre]"
  const p = (v) => { const [core, pre] = v.replace(/^v/, "").split("-"); return [...core.split(".").map(Number), pre]; };
  const [x, y] = [p(a), p(b)];
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] - y[i];
  if (x[3] === y[3]) return 0;
  return x[3] === undefined ? 1 : y[3] === undefined ? -1 : x[3] < y[3] ? -1 : 1;
};

// ---- Local -------------------------------------------------------------------------------
const remoteUrl = git("remote", "get-url", "origin") || "";
const repo = remoteUrl.replace(/^(git@|ssh:\/\/git@|https:\/\/)github\.com[:/]/, "").replace(/\.git$/, "") || "Lin8x/FluidBudgeting";
const hasMain = git("rev-parse", "-q", "--verify", "refs/remotes/origin/main") !== null;
const latestTag = git("describe", "--tags", "--abbrev=0", "--match", "v*", "HEAD");
let ahead = null, behind = null;
if (hasMain) {
  const lr = git("rev-list", "--left-right", "--count", "HEAD...refs/remotes/origin/main");
  if (lr) [ahead, behind] = lr.split(/\s+/).map(Number);
}
const local = {
  branch: git("rev-parse", "--abbrev-ref", "HEAD"),
  version: versionIn(git("show", "HEAD:Cargo.toml")),
  latest_tag: latestTag,
  commit: short(git("rev-parse", "HEAD")),
  subject: git("log", "-1", "--format=%s"),
  uncommitted: (git("status", "--porcelain") || "").split("\n").filter(Boolean).length,
  ahead, behind,
};

// ---- main on GitHub (as of the last fetch) -------------------------------------------------
const main = hasMain ? {
  version: versionIn(git("show", "refs/remotes/origin/main:Cargo.toml")),
  commit: short(git("rev-parse", "refs/remotes/origin/main")),
  subject: git("log", "-1", "--format=%s", "refs/remotes/origin/main"),
  date: git("log", "-1", "--format=%cs", "refs/remotes/origin/main"),
} : null;

// ---- GitHub API ----------------------------------------------------------------------------
let ghSource = env.STATUS_OFFLINE === "1" ? "offline" : env.STATUS_GH === "1" ? "gh" : "public API";
let ghError = null;
function api(path) {
  if (env.STATUS_OFFLINE === "1") return null;
  try {
    const out = env.STATUS_GH === "1"
      ? execFileSync("gh", ["api", path], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], timeout: 20000 })
      : execFileSync("curl", ["-fsSL", "--max-time", "15", "-H", "Accept: application/vnd.github+json", `https://api.github.com/${path}`],
          { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
    return JSON.parse(out);
  } catch (e) {
    ghError ??= ((e.stderr || "").toString().trim().split("\n")[0] || e.message).slice(0, 200);
    return null;
  }
}
const releasesRaw = api(`repos/${repo}/releases?per_page=30`);
const reachable = Array.isArray(releasesRaw);
const releases = reachable ? releasesRaw : [];
const byDate = (a, b) => new Date(b.published_at || b.created_at) - new Date(a.published_at || a.created_at);
const published = releases.filter((r) => !r.draft).sort(byDate);
const describe = (r) => {
  if (!r) return null;
  const names = new Set((r.assets || []).map((a) => a.name));
  const missing = EXPECTED_ASSETS.filter((n) => !names.has(n));
  return {
    version: r.tag_name.replace(/^v/, ""), tag: r.tag_name,
    date: (r.published_at || r.created_at || "").slice(0, 10),
    channel: r.prerelease ? "beta" : "stable",
    assets: names.size, missing_assets: missing, signed_sums: names.has("SHA256SUMS.asc"),
    url: r.html_url,
  };
};
const newest = describe(published[0]);
const stable = describe(published.find((r) => !r.prerelease));
const pre = published.find((r) => r.prerelease);
const newerPre = pre && stable && cmpVer(pre.tag_name, stable.tag) > 0 ? describe(pre) : (pre && !stable ? describe(pre) : null);
const drafts = releases.filter((r) => r.draft).map((r) => ({ tag: r.tag_name, name: r.name, url: r.html_url }));

let releasePrs = [], workflows = [];
if (reachable) {
  const prs = api(`repos/${repo}/pulls?state=open&per_page=100`) || [];
  releasePrs = prs.filter((p) => /release/i.test(p.title) || /release/i.test(p.head?.ref || ""))
    .map((p) => ({ number: p.number, title: p.title, url: p.html_url }));
  const runs = (api(`repos/${repo}/actions/workflows/release.yml/runs?per_page=10`) || {}).workflow_runs || [];
  // Running ones, plus failures newer than the latest successful run.
  const lastOk = runs.find((r) => r.conclusion === "success");
  workflows = runs.filter((r) => r.status !== "completed" ||
      (!["success", "skipped", "cancelled"].includes(r.conclusion) && (!lastOk || r.id > lastOk.id)))
    .map((r) => ({ id: r.id, tag: r.head_branch, state: r.status !== "completed" ? r.status : r.conclusion,
                   started: (r.run_started_at || r.created_at || "").slice(0, 16).replace("T", " "), url: r.html_url }));
}

// ---- Waiting to be released ----------------------------------------------------------------
// Measured from the newest published release (falling back to the newest v* tag if GitHub is out of reach).
const baseTag = newest?.tag || git("describe", "--tags", "--abbrev=0", "--match", "v*", hasMain ? "refs/remotes/origin/main" : "HEAD");
const target = hasMain ? "refs/remotes/origin/main" : "HEAD";
const baseKnown = baseTag && git("rev-parse", "-q", "--verify", `refs/tags/${baseTag}`) !== null;
const log = baseKnown ? git("log", "--no-merges", "--format=%h%x09%s", `${baseTag}..${target}`) : null;
const groups = {};
const pending = (log || "").split("\n").filter(Boolean).map((line) => {
  const [hash, ...rest] = line.split("\t");
  const subject = rest.join("\t");
  const m = subject.match(/^(\w+)(\([^)]*\))?(!)?:/);
  const type = m ? m[1].toLowerCase() : "other";
  (groups[type] ||= []).push({ hash, subject });
  return { hash, type, breaking: !!m?.[3], subject };
});
let nextVersion = null, nextFrom = null;
if (pending.length && baseTag) {
  // Prefer git-cliff (same rules as release.sh). It reads HEAD, so only use it when HEAD is main.
  if (env.STATUS_CLIFF && local.commit && main && local.commit === main.commit) {
    try {
      nextVersion = execFileSync("git-cliff", ["--bumped-version"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim().replace(/^v/, "");
      nextFrom = "git-cliff";
    } catch {}
  }
  if (!nextVersion) {  // cliff.toml: features always bump minor, breaking changes don't force a major
    const [a, b, c] = baseTag.replace(/^v/, "").split("-")[0].split(".").map(Number);
    const bumps = pending.filter((p) => !(p.type === "chore" && /^chore\(release\)/.test(p.subject)));
    if (bumps.some((p) => p.type === "feat")) nextVersion = `${a}.${b + 1}.0`;
    else if (bumps.length) nextVersion = `${a}.${b}.${c + 1}`;
    nextFrom = "estimate";
  }
}

// ---- Summary ---------------------------------------------------------------------------------
const rel = newest?.version || (baseTag || "").replace(/^v/, "") || null;
let summary;
const parts = [];
if (!rel) summary = "No releases yet.";
else if (!pending.length && local.version === main?.version && main?.version === rel && !local.ahead && !local.behind && !local.uncommitted)
  summary = `Up to date: local = main = release ${rel}`;
else {
  if (pending.length) parts.push(`main is ${pending.length} commit${pending.length === 1 ? "" : "s"} ahead of release ${rel}${nextVersion ? ` → next would be ${nextVersion}` : ""}`);
  else parts.push(`main = release ${rel}`);
  if (local.behind) parts.push(`local is ${local.behind} behind main (git pull)`);
  if (local.ahead) parts.push(`local is ${local.ahead} ahead of main (git push)`);
  if (local.uncommitted) parts.push(`${local.uncommitted} uncommitted change${local.uncommitted === 1 ? "" : "s"}`);
  if (local.branch !== "main") parts.push(`on branch ${local.branch}`);
  summary = parts.join("; ");
}
if (!hasMain) summary += " (origin/main unknown: run without --no-fetch once)";
if (workflows.some((w) => w.state === "in_progress" || w.state === "queued")) summary += "; a release is building";
if (workflows.some((w) => !["in_progress", "queued"].includes(w.state))) summary += "; a release workflow failed";
if (newest && newest.missing_assets.length) summary += `; release ${newest.version} is missing ${newest.missing_assets.length} file(s)`;

const github = { reachable, source: ghSource, error: reachable ? null : ghError };
if (asJson) {
  console.log(JSON.stringify({
    repo, fetched: env.STATUS_FETCH === "1" && !env.STATUS_FETCH_NOTE, fetch_error: env.STATUS_FETCH_NOTE || null,
    github, local, main, release: { newest, stable, newer_prerelease: newerPre },
    pending: { since: baseTag, commits: pending.length, groups, next_version: nextVersion, next_version_from: nextFrom,
               drafts, release_prs: releasePrs, release_workflows: workflows },
    summary,
  }, null, 2));
  process.exit(0);
}

// ---- Text output -----------------------------------------------------------------------------
const tty = process.stdout.isTTY;
const c = (code) => (s) => (tty ? `\x1b[${code}m${s}\x1b[0m` : s);
const bold = c(1), dim = c(2), green = c(32), yellow = c(33), red = c(31);
const head = (s) => console.log(`\n${bold(s)}`);
const row = (k, v) => console.log(`  ${k.padEnd(14)} ${v}`);

if (env.STATUS_FETCH === "0") console.log(dim("(not fetched: origin/main and tags are as of your last fetch)"));
if (env.STATUS_FETCH_NOTE) console.log(yellow(`warning: ${env.STATUS_FETCH_NOTE}. Showing origin/main as of your last fetch.`));

head("Local");
row("Branch", local.branch === "main" ? local.branch : yellow(`${local.branch} (not main)`));
row("Version", local.version || "?");
row("Latest tag", local.latest_tag || dim("none"));
row("Commit", `${local.commit} ${dim(local.subject || "")}`);
row("Uncommitted", local.uncommitted ? yellow(`${local.uncommitted} changed file(s)`) : green("none"));
row("vs origin/main", ahead === null ? dim("unknown") : !ahead && !behind ? green("in sync")
  : [ahead && yellow(`${ahead} ahead`), behind && yellow(`${behind} behind`)].filter(Boolean).join(", "));

head("main on GitHub");
if (main) { row("Version", main.version || "?"); row("Commit", `${main.commit} ${dim(`${main.date} ${main.subject}`)}`); }
else row("", dim("origin/main not known yet (run without --no-fetch)"));

head("Latest release");
if (!reachable) {
  console.log(`  ${yellow(env.STATUS_OFFLINE === "1" ? "Not checked (--offline)." : `Can't reach GitHub (${ghSource}): ${ghError || "no response"}`)}`);
} else if (!newest) {
  console.log(`  ${dim("No published releases yet.")}`);
} else {
  const show = (label, r) => {
    row(label, `${bold(r.version)}  ${r.date}  ${r.channel === "stable" ? green("stable") : yellow("beta")}`);
    const ok = !r.missing_assets.length;
    row("Files", ok ? green(`all ${EXPECTED_ASSETS.length} expected files, SHA256SUMS.asc signed`)
      : red(`missing ${r.missing_assets.length}: ${r.missing_assets.join(", ")}`) + (r.signed_sums ? "" : red(" (no SHA256SUMS.asc)")));
    row("Link", dim(r.url));
  };
  show("Newest", newest);
  if (stable && stable.tag !== newest.tag) show("Stable", stable);
  if (newerPre && newerPre.tag !== newest.tag) show("Pre-release", newerPre);
}

head(`Waiting to be released${baseTag ? ` (since ${baseTag})` : ""}`);
if (!baseTag) console.log(`  ${dim("No release tag yet.")}`);
else if (!baseKnown) console.log(`  ${yellow(`Tag ${baseTag} isn't in your clone; run without --no-fetch.`)}`);
else if (!pending.length) console.log(`  ${green("Nothing: main is the release.")}`);
else {
  const order = ["feat", "fix", "perf", "refactor", "docs", "style", "test", "build", "ci", "chore", "revert", "other"];
  const types = Object.keys(groups).sort((a, b) => (order.indexOf(a) + 1 || 99) - (order.indexOf(b) + 1 || 99));
  for (const t of types) {
    console.log(`  ${bold(t)} (${groups[t].length})`);
    for (const p of groups[t]) console.log(`    ${dim(p.hash)} ${p.subject}`);
  }
  row("Next version", nextVersion ? `${bold(nextVersion)}${nextFrom === "estimate" ? dim(" (estimated from commit types; release.sh uses git-cliff)") : ""}` : dim("no version bump"));
}
if (reachable) {
  row("Drafts", drafts.length ? yellow(drafts.map((d) => d.tag).join(", ")) : dim(ghSource === "gh" ? "none" : "none visible (sign in to gh to see drafts)"));
  row("Release PRs", releasePrs.length ? yellow(releasePrs.map((p) => `#${p.number} ${p.title}`).join("; ")) : dim("none"));
  row("Workflows", workflows.length
    ? workflows.map((w) => `${w.state === "in_progress" || w.state === "queued" ? yellow(w.state) : red(w.state)} ${w.tag} (${w.started}) ${dim(w.url)}`).join("\n" + " ".repeat(17))
    : dim("none running or failed"));
}

console.log(`\n${bold(summary)}`);
JS
