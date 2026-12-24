#!/usr/bin/env bash
# Export every app icon, for every platform, from the layered SVGs in design/icons/.
#   scripts/icons.sh           draw everything again (needs Chrome, or Playwright's Chromium)
#   scripts/icons.sh --check   only check that the exports match the sources (fast, no browser)
# Never edit or resize an exported file by hand: change the source, run this, commit both.
source "$(dirname "$0")/lib.sh"
case "${1:-}" in "" | --check) ;; -h | --help) sed -n '2,5p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;; *) die "unknown option $1 (try --help)" ;; esac
need node
[ "${1:-}" = --check ] || [ -d web/node_modules/playwright-core ] || die "Web dependencies are not installed. Run scripts/setup.sh."
exec node scripts/icons.mjs "$@"
