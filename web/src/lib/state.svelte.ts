// App-wide UI state (Svelte 5 runes).

export type View = "overview" | "goals" | "economy" | "spending" | "transactions" | "budgets" | "accounts" | "investments" | "forecast" | "apps" | "settings";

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
  toast: "" as string,
  toastKind: "info" as "info" | "error",
  busy: "" as string,
  updateReady: false,
  online: navigator.onLine,
  lastAuto: 0,
  settings: {} as Record<string, any>,
  sidebar: true,
  onboarding: false,
  /** Settings section to open next (deep links from suggestions). */
  settingsSection: "" as string,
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
