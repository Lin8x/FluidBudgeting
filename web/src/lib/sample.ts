// Switching between sample data and your own budget. Both keep About you, features and
// preferences (the core carries those settings across), so nothing has to be typed again.
import { call } from "./core";
import { ui, refresh, toast } from "./state.svelte";
import { t } from "./i18n";

/** Clear the sample data and start an empty budget, then walk through setup. */
export async function startFresh(): Promise<void> {
  try {
    await call("start_fresh");
    ui.settings = await call("settings");
    ui.onboardingReplay = false;
    ui.onboarding = true;
    ui.view = "overview";
    refresh();
  } catch (e: any) {
    toast(e?.message ?? String(e), "error");
  }
}

/** Look around with sample data (only offered while the budget is still empty). */
export async function trySample(): Promise<void> {
  try {
    await call("try_sample");
    ui.settings = await call("settings");
    ui.onboarding = false;
    ui.view = "overview";
    refresh();
    toast(t("sample.on"));
  } catch (e: any) {
    toast(e?.message ?? String(e), "error");
  }
}
