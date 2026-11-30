<script lang="ts">
  import { onMount } from "svelte";
  import * as core from "./lib/core";
  import { ui, refresh, setHide, toast, type View } from "./lib/state.svelte";
  import { t } from "./lib/i18n";
  import { isMac, onPrivacyChange, isTauri } from "./lib/platform";
  import { runAuto, startAuto, stopAuto } from "./lib/automation";
  import { install, maybeAutoCheck, registerServiceWorker } from "./lib/updates";
  import Icon from "./components/Icon.svelte";
  import Lock from "./views/Lock.svelte";
  import Overview from "./views/Overview.svelte";
  import Spending from "./views/Spending.svelte";
  import Transactions from "./views/Transactions.svelte";
  import Budgets from "./views/Budgets.svelte";
  import Accounts from "./views/Accounts.svelte";
  import Investments from "./views/Investments.svelte";
  import Forecast from "./views/Forecast.svelte";
  import Goals from "./views/Goals.svelte";
  import Economy from "./views/Economy.svelte";
  import Apps from "./views/Apps.svelte";
  import Settings from "./views/Settings.svelte";
  import Onboarding from "./views/Onboarding.svelte";

  const allNav: { id: View; icon: string; section?: string; feature?: string[] }[] = [
    { id: "overview", icon: "overview" },
    { id: "goals", icon: "flag", feature: ["goals", "comparisons"] },
    { id: "spending", icon: "spending" },
    { id: "transactions", icon: "transactions" },
    { id: "budgets", icon: "budgets" },
    { id: "accounts", icon: "accounts", section: "wealth" },
    { id: "investments", icon: "investments", feature: ["investments"] },
    { id: "forecast", icon: "forecast", feature: ["net_worth"] },
    { id: "economy", icon: "globe", feature: ["inflation", "salary_check", "benefits"] },
    { id: "apps", icon: "apps", section: "more" },
    { id: "settings", icon: "settings" },
  ];
  const on = (f: string) => ui.settings.features?.[f] !== false;
  const nav = $derived(allNav.filter((n) => !n.feature || n.feature.some(on)));
  const mobileNav: View[] = ["overview", "spending", "transactions", "accounts", "settings"];

  let idleTimer: ReturnType<typeof setTimeout> | undefined;
  let hiddenAt = 0;
  let updateInfo = $state<{ version?: string } | null>(null);

  function lockNow() {
    core.lock();
    stopAuto();
    ui.locked = true;
    ui.settings = {};
    ui.view = "overview";
  }

  function autoLockMs(): number {
    const m = Number(ui.settings.auto_lock_min ?? 5);
    return m > 0 ? m * 60_000 : 0;
  }

  function bump() {
    clearTimeout(idleTimer);
    const ms = autoLockMs();
    if (!ui.locked && ms) idleTimer = setTimeout(lockNow, ms);
  }

  async function unlocked() {
    ui.locked = false;
    ui.settings = await core.call("settings");
    ui.currency = ui.settings.currency ?? "USD";
    startAuto();
    bump();
    refresh();
  }

  function go(v: View) {
    ui.view = v;
  }

  function keys(e: KeyboardEvent) {
    bump();
    if (ui.locked) return;
    const mod = isMac ? e.metaKey : e.ctrlKey;
    if (!mod) return;
    const n = Number(e.key);
    if (n >= 1 && n <= nav.length) {
      e.preventDefault();
      go(nav[n - 1].id);
    } else if (e.key === "l" || e.key === "L") {
      e.preventDefault();
      lockNow();
    } else if (e.key === "," ) {
      e.preventDefault();
      go("settings");
    } else if (e.shiftKey && (e.key === "h" || e.key === "H")) {
      e.preventDefault();
      setHide(!ui.hideAmounts);
    } else if (e.key === "r" && !e.shiftKey) {
      e.preventDefault();
      runAuto(true).then(() => toast(t("synced")));
    } else if (e.key === "\\") {
      e.preventDefault();
      ui.sidebar = !ui.sidebar;
    }
  }

  onMount(() => {
    core.boot().then(() => {
      ui.hasVault = core.status().has_vault;
      ui.ready = true;
    });
    registerServiceWorker();
    if (isTauri) maybeAutoCheck().then((i) => i?.available && (updateInfo = i));
    const off = onPrivacyChange((hidden) => {
      ui.shielded = hidden && ui.settings.privacy_screen !== false;
      if (hidden) hiddenAt = Date.now();
      else if (!ui.locked && hiddenAt && autoLockMs() && Date.now() - hiddenAt > Math.min(autoLockMs(), 60_000)) lockNow();
    });
    const online = () => (ui.online = navigator.onLine);
    addEventListener("offline", online);
    addEventListener("online", online);
    return () => {
      off();
      removeEventListener("offline", online);
      removeEventListener("online", online);
    };
  });
</script>

<svelte:window onkeydown={keys} onpointerdown={bump} />

{#if !ui.ready}
  <div class="splash" aria-busy="true"></div>
{:else if ui.locked}
  <Lock onunlock={unlocked} />
{:else}
  <div class="window" class:nosidebar={!ui.sidebar}>
    <aside class="sidebar" aria-label={t("nav.label")}>
      <div class="brand row"><img src="./icons/icon-192.png" alt="" width="22" height="22" /> <strong>FluidBudgeting</strong></div>
      <nav>
        {#each nav as n, i}
          {#if n.section}<div class="section">{t("nav.section." + n.section)}</div>{/if}
          <button class="item" aria-current={ui.view === n.id ? "page" : undefined} onclick={() => go(n.id)} title="{t('nav.' + n.id)} ({isMac ? '⌘' : 'Ctrl+'}{i + 1})">
            <Icon name={n.icon} />{t("nav." + n.id)}
          </button>
        {/each}
      </nav>
      <div class="spacer"></div>
      <div class="foot">
        {#if !ui.online}<span class="chip">{t("offline")}</span>{/if}
        <button class="icon-btn" onclick={() => setHide(!ui.hideAmounts)} title={t("hideAmounts")} aria-pressed={ui.hideAmounts}><Icon name={ui.hideAmounts ? "eyeoff" : "eye"} /></button>
        <button class="icon-btn" onclick={() => runAuto(true).then(() => toast(t("synced")))} title={t("syncNow")}><Icon name="sync" /></button>
        <button class="icon-btn" onclick={lockNow} title="{t('lockNow')} ({isMac ? '⌘' : 'Ctrl+'}L)"><Icon name="lock" /></button>
      </div>
    </aside>
    <main class="content" id="main">
      {#if ui.updateReady || updateInfo}
        <div class="banner row" role="status">
          <Icon name="download" /> {updateInfo?.version ? t("update.readyV", { v: updateInfo.version }) : t("update.ready")}
          <span class="spacer"></span>
          <button class="btn primary" onclick={() => (updateInfo ? go("settings") : install())}>{ui.updateReady ? t("update.reload") : t("update.view")}</button>
        </div>
      {/if}
      {#key ui.view}
        {#if ui.view === "overview"}<Overview />
        {:else if ui.view === "spending"}<Spending />
        {:else if ui.view === "transactions"}<Transactions />
        {:else if ui.view === "budgets"}<Budgets />
        {:else if ui.view === "accounts"}<Accounts />
        {:else if ui.view === "investments"}<Investments />
        {:else if ui.view === "forecast"}<Forecast />
        {:else if ui.view === "goals"}<Goals />
        {:else if ui.view === "economy"}<Economy />
        {:else if ui.view === "apps"}<Apps />
        {:else}<Settings onlock={lockNow} />{/if}
      {/key}
    </main>
    <nav class="tabbar" aria-label={t("nav.label")}>
      {#each mobileNav as id}
        {@const n = allNav.find((x) => x.id === id)!}
        <button aria-current={ui.view === id ? "page" : undefined} onclick={() => go(id)}><Icon name={n.icon} size={22} /><span>{t("nav." + id)}</span></button>
      {/each}
    </nav>
  </div>
  {#if ui.onboarding}<Onboarding />{/if}
{/if}

{#if ui.shielded && !ui.locked}
  <div class="shield" aria-hidden="true"><img src="./icons/icon-192.png" alt="" width="64" height="64" /></div>
{/if}

{#if ui.toast}
  <div class="toast" class:error={ui.toastKind === "error"} role={ui.toastKind === "error" ? "alert" : "status"}>{ui.toast}</div>
{/if}

<style>
  .splash { height: 100%; background: var(--bg); }
  .window { display: grid; grid-template-columns: 220px 1fr; height: 100%; }
  .window.nosidebar { grid-template-columns: 0 1fr; }
  .window.nosidebar .sidebar { visibility: hidden; }
  .sidebar { display: flex; flex-direction: column; background: var(--sidebar); backdrop-filter: saturate(180%) blur(20px); -webkit-backdrop-filter: saturate(180%) blur(20px); border-right: 0.5px solid var(--line-strong); padding: 14px 10px 10px; min-width: 0; overflow: hidden; }
  .brand { padding: 4px 8px 14px; gap: 8px; font-size: 13.5px; }
  .brand img { border-radius: 6px; }
  .section { font-size: 11px; font-weight: 650; color: var(--text-3); padding: 14px 10px 4px; }
  .item { display: flex; align-items: center; gap: 9px; width: 100%; border: 0; background: none; padding: 6px 10px; border-radius: 7px; color: var(--text); text-align: left; font-weight: 500; }
  .item :global(svg) { color: var(--accent); }
  .item:hover { background: var(--line); }
  .item[aria-current="page"] { background: var(--accent-soft); }
  .foot { display: flex; gap: 2px; align-items: center; padding: 6px 4px 0; border-top: 0.5px solid var(--line); }
  .content { overflow: auto; padding: 22px 26px 40px; min-width: 0; background: var(--window); }
  .banner { background: var(--accent-soft); border-radius: 10px; padding: 8px 12px; margin-bottom: 14px; color: var(--text); }
  .tabbar { display: none; }
  .shield { position: fixed; inset: 0; z-index: 100; display: grid; place-items: center; background: var(--bg); }
  .shield img { border-radius: 16px; opacity: .8; }
  .toast { position: fixed; left: 50%; bottom: 24px; transform: translateX(-50%); z-index: 90; background: var(--text); color: var(--window); padding: 9px 16px; border-radius: 10px; box-shadow: var(--shadow); max-width: min(520px, 90vw); font-weight: 520; }
  .toast.error { background: var(--bad); color: #fff; }

  @media (max-width: 760px) {
    .window, .window.nosidebar { grid-template-columns: 1fr; grid-template-rows: 1fr auto; }
    .sidebar { display: none; }
    .content { padding: calc(14px + env(safe-area-inset-top)) 14px 20px; }
    .tabbar { display: flex; justify-content: space-around; border-top: 0.5px solid var(--line-strong); background: var(--sidebar); backdrop-filter: saturate(180%) blur(20px); -webkit-backdrop-filter: saturate(180%) blur(20px); padding: 4px 0 calc(4px + env(safe-area-inset-bottom)); }
    .tabbar button { display: grid; justify-items: center; gap: 2px; border: 0; background: none; color: var(--text-3); font-size: 10.5px; padding: 4px 8px; min-width: 56px; min-height: 44px; }
    .tabbar button[aria-current="page"] { color: var(--accent); }
    .toast { bottom: calc(80px + env(safe-area-inset-bottom)); }
  }
</style>
