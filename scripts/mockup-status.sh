#!/usr/bin/env bash
# Which UI mockups in mockups/ are current and which are stale? Read-only.
#
#   scripts/mockup-status.sh [--json] [--strict] [name...]
#   --json     machine-readable output on stdout
#   --strict   exit 1 if any mockup is stale (for CI or a pre-push hook)
#
# A mockup is stale when any real source file it stands for (mockup.json "sources", paths or
# globs) has changed since the commit it was last checked against the real app ("checked_at",
# set when the real screens are built or the mockup is updated), else since the commit it was
# approved at or drawn from ("commit"), including uncommitted changes. Stale mockups are not a reliable reference: check the real app, then
# update and republish the mockup, or mark it superseded. See mockups/README.md.
source "$(dirname "$0")/lib.sh"
json=0; strict=0; names=()
for a in "$@"; do case "$a" in
  --json) json=1 ;; --strict) strict=1 ;;
  -h | --help) sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  -*) die "unknown option $a (try --help)" ;;
  *) names+=("$a") ;;
esac; done
need git node

exec env MS_JSON=$json MS_STRICT=$strict MS_NAMES="${names[*]:-}" node - <<'JS'
const { execFileSync } = require("child_process");
const fs = require("fs");
const path = require("path");
const git = (...a) => execFileSync("git", a, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
const asJson = process.env.MS_JSON === "1";
const only = (process.env.MS_NAMES || "").split(" ").filter(Boolean);
const tty = process.stdout.isTTY && !asJson;
const c = (code, s) => (tty ? `\x1b[${code}m${s}\x1b[0m` : s);
const YEAR = 365 * 864e5;

const dirs = fs.existsSync("mockups")
  ? fs.readdirSync("mockups").filter((d) => fs.existsSync(path.join("mockups", d, "mockup.json"))).sort()
  : [];
const rows = [];
for (const name of dirs) {
  if (only.length && !only.includes(name)) continue;
  const row = { name, state: "current", problems: [], changed: [] };
  let m;
  try {
    m = JSON.parse(fs.readFileSync(path.join("mockups", name, "mockup.json"), "utf8"));
  } catch (e) {
    rows.push({ ...row, state: "broken", problems: ["mockup.json does not parse: " + e.message] });
    continue;
  }
  Object.assign(row, { title: m.title || name, status: m.status || "draft", artifact: m.artifact || "", commit: m.commit || "", approved_on: m.approved_on || "", checked_at: m.checked_at || "", superseded_by: m.superseded_by || "" });
  for (const f of ["index.html", "app.js"]) if (!fs.existsSync(path.join("mockups", name, f))) row.problems.push(`missing ${f}`);
  if (!row.artifact) row.problems.push("no artifact link");
  if (row.status === "superseded") {
    row.state = "superseded";
  } else {
    const sources = m.sources || [];
    if (!sources.length) row.problems.push("no sources listed");
    let known = false;
    const base = row.checked_at || row.commit;
    if (base) {
      try { git("cat-file", "-e", base + "^{commit}"); known = true; } catch { row.problems.push(`commit ${base} is not in this clone (try git fetch)`); }
    } else row.problems.push("no commit recorded");
    if (known && sources.length) {
      const specs = sources.map((s) => ":(glob)" + s);
      const out = git("diff", "--name-only", base, "--", ...specs);
      const untracked = git("ls-files", "--others", "--exclude-standard", "--", ...specs);
      row.changed = [...new Set([...out.split("\n"), ...untracked.split("\n")].filter(Boolean))];
      if (row.changed.length) row.state = "stale";
    } else if (!known) row.state = "unknown";
    if (row.status === "approved" && row.approved_on && Date.now() - Date.parse(row.approved_on) > YEAR)
      row.problems.push("approved over a year ago: compare it with current platform conventions (Material 3, Apple HIG, Fluent)");
    if (row.status === "approved" && !row.approved_on) row.problems.push("approved but no approval date");
  }
  rows.push(row);
}

if (asJson) {
  console.log(JSON.stringify(rows, null, 2));
} else if (!rows.length) {
  console.log(only.length ? "No mockup by that name in mockups/." : "No mockups yet. See mockups/README.md.");
} else {
  const colour = { current: "32", stale: "33", superseded: "2", unknown: "33", broken: "31" };
  for (const r of rows) {
    const label = `${r.status}, ${r.state}`;
    console.log(`${c("1", r.name)}  ${c(colour[r.state] || "0", label)}${r.title && r.title !== r.name ? "  " + r.title : ""}`);
    if (r.artifact) console.log(`  ${r.artifact}`);
    if (r.status === "approved") console.log(`  approved ${r.approved_on || "?"} at ${(r.commit || "?").slice(0, 10)}`);
    else if (r.commit && r.state !== "superseded") console.log(`  drawn from ${r.commit.slice(0, 10)}`);
    if (r.checked_at && r.state !== "superseded") console.log(`  matches the real app as of ${r.checked_at.slice(0, 10)}`);
    if (r.superseded_by) console.log(`  replaced by ${r.superseded_by}`);
    if (r.changed.length) {
      console.log(`  ${r.changed.length} real file(s) changed since then. Check the real app before trusting this mockup:`);
      for (const f of r.changed.slice(0, 8)) console.log(`    ${f}`);
      if (r.changed.length > 8) console.log(`    ...and ${r.changed.length - 8} more`);
    }
    for (const p of r.problems) console.log(`  ${c("33", "note:")} ${p}`);
  }
}
if (process.env.MS_STRICT === "1" && rows.some((r) => r.state === "stale" || r.state === "broken")) process.exit(1);
JS
