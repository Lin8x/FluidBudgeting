// App-wide UI state (Svelte 5 runes).
import { savedIcon } from "./appicon";

export type View = "overview" | "insights" | "goals" | "economy" | "moving" | "portfolio" | "transfers" | "spending" | "transactions" | "budgets" | "accounts" | "networth" | "advice" | "investments" | "forecast" | "apps" | "settings";

export const ui = $state({
  ready: false,
  hasVault: false,
  locked: true,
  view: "overview" as View,
  /** Bumped after every change, so views reload their data. */
  rev: 0,
  hideAmounts: localStorage.getItem("fb.hide") === "1",
  /** Covered by the privacy screen (app in background). */
  shielded: false,
  currency: "USD",
  theme: (localStorage.getItem("fb.theme") as "system" | "light" | "dark") ?? "system",
  /** The chosen app icon, also shown inside the app. */
  appIcon: savedIcon(),
  toast: "" as string,
  toastKind: "info" as "info" | "error",
  busy: "" as string,
  updateReady: false,
  online: navigator.onLine,
  lastAuto: 0,
  settings: {} as Record<string, any>,
  sidebar: true,
  onboarding: false,
  onboardingReplay: false,
  /** Show the guided tour (after onboarding). */
  tour: false,
  /** Offer biometric unlock after this unlock. */
  bioPrompt: false,
  /** Settings section to open next (deep links from suggestions). */
  settingsSection: "" as string,
  /** Category filter to open Transactions with (from a click elsewhere). */
  txnCategory: "" as string,
  /** Destination to open the moving calculator with (from an Ask answer). */
  moveTo: "" as string,
  /** Account to open in Accounts (from Net worth or Advice), or "review" / "emergency" for those sheets. */
  editAccount: "" as string,
});

let toastTimer: ReturnType<typeof setTimeout> | undefined;
export function toast(msg: string, kind: "info" | "error" = "info"): void {
  ui.toast = msg;
  ui.toastKind = kind;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (ui.toast = ""), kind === "error" ? 6000 : 3000);
}

export function refresh(): void {
  ui.rev++;
}

export function setTheme(t: "system" | "light" | "dark"): void {
  ui.theme = t;
  localStorage.setItem("fb.theme", t);
  if (t === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = t;
}

export function setHide(h: boolean): void {
  ui.hideAmounts = h;
  localStorage.setItem("fb.hide", h ? "1" : "0");
}

/** The mask that stands in for an amount while "Hide amounts" is on. */
export const MASK = "•••••";

/** Did this click land on masked dots? Tapping them shows amounts again. */
export function onMask(e: MouseEvent): boolean {
  const d = document as any;
  let node: Node | null = null;
  let off = -1;
  if (d.caretPositionFromPoint) {
    const c = d.caretPositionFromPoint(e.clientX, e.clientY);
    if (c) (node = c.offsetNode), (off = c.offset);
  } else if (d.caretRangeFromPoint) {
    const r: Range | null = d.caretRangeFromPoint(e.clientX, e.clientY);
    if (r) (node = r.startContainer), (off = r.startOffset);
  }
  if (node?.nodeType === Node.TEXT_NODE) {
    // The caret sits between characters: the dot is on either side of it.
    const s = node.textContent ?? "";
    if (s[off] === "•" || s[off - 1] === "•") return true;
    if (s.includes(MASK)) return false;
  }
  // Fallback: an element whose own text is only the mask (a table cell, a big figure).
  const el = e.target as HTMLElement | null;
  return !!el && el.childElementCount === 0 && el.textContent?.trim() === MASK;
}

/** The sidebar groups views into a few sections; each section shows its views as tabs. */
export type Section = "home" | "activity" | "plan" | "wealth" | "insights" | "settings";
export const SECTIONS: { id: Section; icon: string; views: { id: View; feature?: string[] }[] }[] = [
  { id: "home", icon: "overview", views: [{ id: "overview" }] },
  { id: "activity", icon: "transactions", views: [{ id: "spending" }, { id: "transactions" }] },
  { id: "plan", icon: "target", views: [{ id: "budgets" }, { id: "goals", feature: ["goals", "comparisons"] }, { id: "transfers", feature: ["transfers"] }] },
  { id: "wealth", icon: "accounts", views: [{ id: "accounts" }, { id: "networth" }, { id: "advice" }, { id: "investments", feature: ["investments"] }, { id: "portfolio", feature: ["portfolio"] }, { id: "forecast", feature: ["net_worth"] }, { id: "apps" }] },
  { id: "insights", icon: "sparkle", views: [{ id: "insights" }, { id: "economy", feature: ["inflation", "salary_check", "benefits"] }, { id: "moving", feature: ["moving"] }] },
  { id: "settings", icon: "settings", views: [{ id: "settings" }] },
];
export function sectionOf(v: View): Section {
  return SECTIONS.find((s) => s.views.some((x) => x.id === v))?.id ?? "home";
}
export function featureOn(f: string): boolean {
  return ui.settings.features?.[f] !== false;
}
