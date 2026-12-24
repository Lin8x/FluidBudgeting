# Mockups

Clickable HTML mockups of new or reworked screens. Each one is approved by the maintainer
**before** the real screens are built, and stays here as a reference afterwards.

A mockup is not app code and is never shipped. The real app stays as described in
[docs/architecture.md](../docs/architecture.md): Svelte for web, desktop and Android, SwiftUI for
iPhone and iPad.

## All mockups

| Mockup | What it covers | Status | Link |
|---|---|---|---|
| [onboarding-motion](onboarding-motion/) | Upgraded first-run onboarding, guided tour, and motion and visuals around the app | approved 2026-12-06 | [Open](https://claude.ai/artifact/HjtBaevRAFyfMPyx9kmhFo) |
| [account-types](account-types/) | Account types (checking, HYSA, 401(k), Roth IRA, HSA, debts and more), net worth split by type, tax and access, and advice from the account mix | draft | [Open](https://claude.ai/artifact/LycFzohNbhiZBcVoPXDWGr) |
| [periods](periods/) | Spending by month, quarter, year and custom ranges with comparisons; bulk edits, splits, re-sorting and budget actions | draft | [Open](https://claude.ai/artifact/BPyAnH3pgu44iVTyQa8Zz8) |
| [app-icons](app-icons/) | Eighteen 3D app icon concepts (bars, wallets, spending rings), the App icon picker in Settings, each platform's versions, and section tiles, avatars and empty-state art. Chosen: the Modern wallet | approved 2026-12-23 | [Open](https://claude.ai/artifact/3kFyZPYUsoxntRtdVhQtHU) |
| [adaptive-layout](adaptive-layout/) | The layout follows the window: phone, medium, wide, very wide, short and very short layouts chosen from width and height, switching live | approved 2026-12-23 | [Open](https://claude.ai/artifact/8PNKSXm8EcM2ztUCZ9cArf) |

Run `scripts/mockup-status.sh` to see which are current and which are stale.

## The process

1. **Mock it up first.** Before building any new or reworked screen, flow or layout, make an
   interactive prototype in `mockups/<name>/`:
   * a plain web page with no framework: `index.html`, `styles.css` and `app.js`
   * it only simulates the app: screens, navigation, states (empty, loading, error) and key
     interactions, including keyboard and touch where the app uses them
   * made-up people and data only
2. **Publish it** as a Claude Artifact, which gives a shareable link to click through.
3. **Review it together.** Share the link and what to try. Change it from feedback and republish to
   the same link. Repeat until the maintainer clearly says it's approved.
4. **Record the approval** in `mockup.json`: status `approved`, the date, the app version and the
   commit. Add the decisions the maintainer made to `notes`.
5. **Build the real screens**, then list their files in `sources` in `mockup.json` and set
   `checked_at` to the commit that has them.
6. **Keep it current.** If the real UI changes later, update the mockup to match and republish it,
   or set status `superseded` with `superseded_by` pointing at its replacement.

Before using a mockup as a reference, run `scripts/mockup-status.sh`. If it's stale, check the real
app instead and offer to update the mockup. Also say when a mockup looks dated next to the
platform's current conventions (Material 3, Apple HIG, Fluent) and offer a refresh.

## mockup.json

```json
{
  "title": "What it covers",
  "artifact": "https://claude.ai/artifact/...",
  "status": "draft | approved | superseded",
  "approved_on": "2026-12-06 or null",
  "app_version": "0.7.1",
  "commit": "the commit it was approved at (for a draft: the commit it was drawn from)",
  "checked_at": "the commit where the real screens last matched it (set when you build or update)",
  "screens": ["The screens and states it stands for"],
  "sources": ["web/src/views/Onboarding.svelte", "apps/ios/**/OnboardingView.swift"],
  "superseded_by": "other-mockup (only when superseded)",
  "notes": ["Short notes on decisions the maintainer made"]
}
```

`sources` are paths or git globs. A mockup is **stale** when any of them changed since
`checked_at` (or `commit` when there is no `checked_at`). After building the real screens, or
after updating the mockup to match a change, set `checked_at` to that commit.

Screenshots go in `mockups/<name>/screenshots/`.
