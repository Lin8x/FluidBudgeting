<script lang="ts">
  import { onMount } from "svelte";
  import * as core from "./lib/core";
  import { ui, refresh, setHide, onMask, toast, SECTIONS, sectionOf, featureOn, type View, type Section } from "./lib/state.svelte";
  import { t } from "./lib/i18n";
  import { isMac, onPrivacyChange, isTauri, biometricAvailable } from "./lib/platform";
  import { runAuto, startAuto, stopAuto } from "./lib/automation";
  import { install, maybeAutoCheck, registerServiceWorker } from "./lib/updates";
  import { layout } from "./lib/layout.svelte";
  import Icon from "./components/Icon.svelte";
  import Lock from "./views/Lock.svelte";
  import Overview from "./views/Overview.svelte";
  import Spending from "./views/Spending.svelte";
  import Transactions from "./views/Transactions.svelte";
  import Budgets from "./views/Budgets.svelte";
  import Accounts from "./views/Accounts.svelte";
  import NetWorth from "./views/NetWorth.svelte";
  import Advice from "./views/Advice.svelte";
  import Investments from "./views/Investments.svelte";
  import Forecast from "./views/Forecast.svelte";
  import Goals from "./views/Goals.svelte";
  import Economy from "./views/Economy.svelte";
  import Moving from "./views/Moving.svelte";
  import BioPrompt from "./components/BioPrompt.svelte";
  import Portfolio from "./views/Portfolio.svelte";
  import Transfers from "./views/Transfers.svelte";
  import Insights from "./views/Insights.svelte";
  import Apps from "./views/Apps.svelte";
  import Settings from "./views/Settings.svelte";
  import Onboarding from "./views/Onboarding.svelte";
  import Tour from "./components/Tour.svelte";

  const nav = $derived(SECTIONS.map((s) => ({ ...s, views: s.views.filter((v) => !v.feature || v.feature.some(featureOn)) })).filter((s) => s.views.length));
  const section = $derived(nav.find((s) => s.id === sectionOf(ui.view)) ?? nav[0]);
  const mobileNav: Section[] = ["home", "activity", "plan", "wealth", "insights"];
  // Remember the last tab in each section.
  const lastTab: Partial<Record<Section, View>> = {};
  $effect(() => {
    lastTab[sectionOf(ui.view)] = ui.view;
  });
  function goSection(id: Section) {
    const s = nav.find((x) => x.id === id);
    if (!s) return;
    const last = lastTab[id];
    ui.view = last && s.views.some((v) => v.id === last) ? last : s.views[0].id;
  }

  let idleTimer: ReturnType<typeof setTimeout> | undefined;
  let hiddenAt = 0;
  let updateInfo = $state<{ version?: string } | null>(null);
  let syncing = $state(false);
  function syncNow() {
    syncing = true;
    runAuto(true)
      .then(() => toast(t("synced")))
      .finally(() => (syncing = false));
  }
  // The sidebar highlight slides to the current section.
  let navEl = $state<HTMLElement>();
  let pill = $state({ top: 0, h: 0 });
  $effect(() => {
    section?.id;
    ui.sidebar;
    layout.nav;
    layout.h;
    const on = navEl?.querySelector<HTMLElement>('[aria-current="page"]');
    pill = on ? { top: on.offsetTop, h: on.offsetHeight } : { top: 0, h: 0 };
  });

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
    if (!ui.onboarding && !localStorage.getItem("fb.bio") && !localStorage.getItem("fb.bioAsked") && (await biometricAvailable())) ui.bioPrompt = true;
  }

  function go(v: View) {
    ui.view = v;
  }
  function openSampleSettings() {
    ui.settingsSection = "security";
    go("settings");
  }

  function keys(e: KeyboardEvent) {
    bump();
    if (ui.locked) return;
    const mod = isMac ? e.metaKey : e.ctrlKey;
    if (!mod) return;
    const n = Number(e.key);
    if (n >= 1 && n <= nav.length) {
      e.preventDefault();
      goSection(nav[n - 1].id);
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
      syncNow();
    } else if (e.key === "\\") {
      e.preventDefault();
      ui.sidebar = !ui.sidebar;
    }
  }

  // Tapping masked dots anywhere shows amounts again, without also opening what they sit in.
  function revealOnTap(e: MouseEvent) {
    if (!ui.hideAmounts || ui.locked || !onMask(e)) return;
    e.preventDefault();
    e.stopPropagation();
    setHide(false);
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

<svelte:window onkeydown={keys} onpointerdown={bump} onclickcapture={revealOnTap} />

{#if !ui.ready}
  <div class="splash" aria-busy="true"></div>
{:else if ui.locked}
  <Lock onunlock={unlocked} />
{:else}
  <div class="window" class:nosidebar={!ui.sidebar && layout.nav === "sidebar"}>
    <aside class="sidebar" aria-label={t("nav.label")}>
      <div class="brand row"><img src="./icons/icon-192.png" alt="" width="22" height="22" /> <strong>FluidBudgeting</strong></div>
      <nav bind:this={navEl}>
        {#if pill.h}<span class="pill" aria-hidden="true" style:top="{pill.top}px" style:height="{pill.h}px"></span>{/if}
        {#each nav as n, i}
          <button class="item" data-tour={n.id} aria-current={section?.id === n.id ? "page" : undefined} onclick={() => goSection(n.id)} title="{t('sec.' + n.id)} ({isMac ? '⌘' : 'Ctrl+'}{i + 1})">
            <Icon name={n.icon} size={18} /><span class="lbl">{t("sec." + n.id)}</span>
          </button>
        {/each}
      </nav>
      <div class="spacer"></div>
      <div class="foot">
        {#if !ui.online}<span class="chip">{t("offline")}</span>{/if}
        {#if ui.settings.sample_data}<button class="icon-btn sample-btn" onclick={openSampleSettings} title={t("sample.title")} aria-label={t("sample.title")}><Icon name="info" /></button>{/if}
        <button class="icon-btn" onclick={() => setHide(!ui.hideAmounts)} title={ui.hideAmounts ? t("showAmounts") : t("hideAmounts")} aria-label={ui.hideAmounts ? t("showAmounts") : t("hideAmounts")} aria-pressed={ui.hideAmounts}><Icon name={ui.hideAmounts ? "eyeoff" : "eye"} /></button>
        <button class="icon-btn" data-tour="sync" onclick={syncNow} title={t("syncNow")} aria-label={t("syncNow")} disabled={syncing}><span class:spinning={syncing}><Icon name="sync" /></span></button>
        <button class="icon-btn" onclick={lockNow} title="{t('lockNow')} ({isMac ? '⌘' : 'Ctrl+'}L)" aria-label={t("lockNow")}><Icon name="lock" /></button>
      </div>
    </aside>
    <main class="content" class:tabbed={section && section.views.length > 1} id="main">
      {#if ui.updateReady || updateInfo}
        <div class="banner row" role="status">
          <Icon name="download" /> {updateInfo?.version ? t("update.readyV", { v: updateInfo.version }) : t("update.ready")}
          <span class="spacer"></span>
          <button class="btn primary" onclick={() => (updateInfo ? go("settings") : install())}>{ui.updateReady ? t("update.reload") : t("update.view")}</button>
        </div>
      {/if}
      {#if ui.settings.sample_data}
        <div class="banner sample row" role="status">
          <Icon name="info" /> <span class="grow"><b>{t("sample.title")}</b> <span class="long">{t("sample.body")}</span></span>
          <button class="btn" onclick={openSampleSettings}><span class="long">{t("sample.clear")}</span><span class="short">{t("sample.clearShort")}</span></button>
        </div>
      {/if}
      {#if section && section.views.length > 1}
        <div class="tabs" role="tablist" aria-label={t("sec." + section.id)}>
          {#each section.views as v}
            <button role="tab" aria-selected={ui.view === v.id} onclick={() => go(v.id)}>{t("nav." + v.id)}</button>
          {/each}
        </div>
        <!-- When height is very tight the tab strip becomes a menu, so the page keeps the room. -->
        <div class="tabsel"><select aria-label={t("sec." + section.id)} value={ui.view} onchange={(e) => go(e.currentTarget.value as View)}>
          {#each section.views as v}<option value={v.id}>{t("nav." + v.id)}</option>{/each}
        </select></div>
      {/if}
      {#key ui.view}
        {#if ui.view === "overview"}<Overview />
        {:else if ui.view === "insights"}<Insights />
        {:else if ui.view === "spending"}<Spending />
        {:else if ui.view === "transactions"}<Transactions />
        {:else if ui.view === "budgets"}<Budgets />
        {:else if ui.view === "accounts"}<Accounts />
        {:else if ui.view === "networth"}<NetWorth />
        {:else if ui.view === "advice"}<Advice />
        {:else if ui.view === "investments"}<Investments />
        {:else if ui.view === "forecast"}<Forecast />
        {:else if ui.view === "goals"}<Goals />
        {:else if ui.view === "economy"}<Economy />
        {:else if ui.view === "moving"}<Moving />
        {:else if ui.view === "portfolio"}<Portfolio />
        {:else if ui.view === "transfers"}<Transfers />
        {:else if ui.view === "apps"}<Apps />
        {:else}<Settings onlock={lockNow} />{/if}
      {/key}
    </main>
    <nav class="tabbar" aria-label={t("nav.label")}>
      {#each mobileNav as id}
        {@const n = SECTIONS.find((x) => x.id === id)!}
        <button data-tour={id} aria-current={section?.id === id ? "page" : undefined} onclick={() => goSection(id)}><Icon name={n.icon} size={22} /><span>{t("sec." + id)}</span></button>
      {/each}
    </nav>
  </div>
  {#if ui.onboarding}<Onboarding />{:else if ui.tour}<Tour />{:else if ui.bioPrompt}<BioPrompt />{/if}
{/if}

{#if ui.shielded && !ui.locked}
  <div class="shield" aria-hidden="true"><img src="./icons/icon-192.png" alt="" width="64" height="64" /></div>
{/if}

{#if ui.toast}
  <div class="toast" class:error={ui.toastKind === "error"} role={ui.toastKind === "error" ? "alert" : "status"}>{ui.toast}</div>
{/if}

<style>
  /* The shell follows lib/layout.svelte.ts: a sidebar on wide windows, a side rail on medium and
     short ones, and a bottom bar in the phone layout. Only the arrangement changes, never what
     you can do. */
  .splash { height: 100%; background: var(--bg); }
  .window { --side-w: 220px; display: grid; grid-template-columns: var(--side-w) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); height: 100%; }
  .window.nosidebar { --side-w: 0px; }
  .window.nosidebar .sidebar { visibility: hidden; }
  :global(html[data-nav="rail"]) .window { --side-w: 76px; }
  .sidebar { display: flex; flex-direction: column; background: var(--sidebar); backdrop-filter: saturate(180%) blur(20px); -webkit-backdrop-filter: saturate(180%) blur(20px); border-right: 0.5px solid var(--line-strong); padding: 14px 10px 10px; min-width: 0; overflow: hidden auto; scrollbar-width: none; padding-left: max(10px, env(safe-area-inset-left)); view-transition-name: sidebar; }
  .brand { padding: 4px 8px 14px; gap: 8px; font-size: 13.5px; white-space: nowrap; }
  .brand img { border-radius: 6px; }
  nav { display: grid; gap: 2px; position: relative; }
  .pill { position: absolute; left: 0; right: 0; border-radius: 8px; background: var(--accent-soft); transition: top var(--t-base) var(--ease-out), height var(--t-base) var(--ease-out); }
  .item { position: relative; }
  .item { display: flex; align-items: center; gap: 11px; width: 100%; border: 0; background: none; padding: 8px 12px; border-radius: 8px; color: var(--text); text-align: left; font-weight: 520; font-size: 14px; white-space: nowrap; }
  .item :global(svg) { color: var(--accent); flex: none; }
  .item:hover { background: var(--line); }
  .item[aria-current="page"], .item[aria-current="page"]:hover { background: none; }
  .foot { display: flex; gap: 2px; align-items: center; padding: 6px 4px 0; border-top: 0.5px solid var(--line); }
  .sample-btn { display: none; color: var(--warn); }
  /* Rail: icons with small labels under them; icons alone when the window is short. */
  :global(html[data-nav="rail"]) .sidebar { padding: 10px 6px; padding-left: max(6px, env(safe-area-inset-left)); }
  :global(html[data-nav="rail"]) .brand { justify-content: center; padding: 4px 0 12px; }
  :global(html[data-nav="rail"]) .brand strong { display: none; }
  :global(html[data-nav="rail"]) .item { flex-direction: column; gap: 3px; padding: 7px 2px; font-size: 11px; text-align: center; border-radius: 12px; }
  :global(html[data-nav="rail"]) .item :global(svg) { width: 22px; height: 22px; }
  :global(html[data-nav="rail"]) .pill { border-radius: 12px; }
  :global(html[data-nav="rail"]) .foot { flex-direction: column; border-top: 0; }
  :global(html[data-nav="rail"]:is([data-h="tiny"], [data-h="compact"])) .item .lbl { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  :global(html[data-nav="rail"]:is([data-h="tiny"], [data-h="compact"])) .item { padding: 8px 2px; }
  :global(html[data-h="tiny"]) .brand { display: none; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .sample-btn { display: inline-grid; }
  .content { overflow: auto; padding: 28px 36px 48px; min-width: 0; background: var(--bg); padding-bottom: calc(48px + var(--kb, 0px)); scroll-padding-bottom: calc(24px + var(--kb, 0px)); padding-right: max(36px, env(safe-area-inset-right)); }
  .content > :global(*) { max-width: 1180px; margin-left: auto; margin-right: auto; animation: rise var(--t-slow) var(--ease-out) both; }
  /* Very wide windows get more columns, but content stops at a readable width. */
  :global(html[data-layout="verywide"]) .content > :global(*) { max-width: 1760px; }
  :global(html[data-layout="medium"]) .content { padding: 22px 24px 40px; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .content { padding: 10px 16px 24px; padding-bottom: calc(24px + var(--kb, 0px)); }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .content :global(.vh) { margin-bottom: 10px; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .content :global(.vh h1) { font-size: 19px; }
  .tabbed :global(.vh > h1) { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  .tabbed :global(.vh) { justify-content: flex-end; }
  .tabs { display: flex; gap: 4px; margin-bottom: 18px; border-bottom: 0.5px solid var(--line-strong); overflow-x: auto; scrollbar-width: none; }
  .tabs button { border: 0; background: none; padding: 8px 12px 10px; font-size: 14px; font-weight: 550; color: var(--text-2); border-bottom: 2px solid transparent; margin-bottom: -0.5px; white-space: nowrap; flex: none; }
  .tabs button:hover { color: var(--text); }
  .tabs button[aria-selected="true"] { color: var(--text); border-bottom-color: var(--accent); }
  :global(html[data-layout="short"]) .tabs { margin-bottom: 10px; }
  :global(html[data-layout="short"]) .tabs button { padding: 4px 10px 6px; }
  .tabsel { display: none; margin-bottom: 8px; }
  :global(html[data-h="tiny"]) .tabs { display: none; }
  :global(html[data-h="tiny"]) .tabsel { display: block; }
  .banner.sample { background: color-mix(in srgb, var(--warn) 14%, transparent); border: 0.5px solid color-mix(in srgb, var(--warn) 40%, transparent); align-items: center; gap: 10px; }
  .banner.sample .grow { flex: 1; min-width: 0; }
  .banner.sample .short { display: none; }
  :global(html:is([data-layout="phone"], [data-nav="rail"])) .banner.sample { padding: 6px 8px 6px 12px; font-size: 13px; }
  :global(html:is([data-layout="phone"], [data-nav="rail"])) .banner.sample .long { display: none; }
  :global(html:is([data-layout="phone"], [data-nav="rail"])) .banner.sample .short { display: inline; }
  :global(html:is([data-layout="phone"], [data-nav="rail"])) .banner.sample .btn { height: 28px; min-height: 28px; font-size: 12.5px; }
  /* Short windows give the banner's height back; the rail's info button stands in for it. */
  :global(html:is([data-layout="short"], [data-h="tiny"])) .banner.sample { display: none; }
  .banner { background: var(--accent-soft); border-radius: 10px; padding: 8px 12px; margin-bottom: 14px; color: var(--text); }
  .tabbar { display: none; }
  .shield { position: fixed; inset: 0; z-index: 100; display: grid; place-items: center; background: var(--bg); }
  .shield img { border-radius: 16px; opacity: .8; }
  .toast { animation: toastIn var(--t-slow) var(--ease-spring) both; }
  @keyframes toastIn { from { opacity: 0; transform: translate(-50%, 20px) scale(0.96); } }
  .toast { position: fixed; left: 50%; bottom: calc(24px + var(--kb, 0px)); transform: translateX(-50%); z-index: 90; background: var(--text); color: var(--window); padding: 9px 16px; border-radius: 10px; box-shadow: var(--shadow); max-width: min(520px, 90vw); font-weight: 520; }
  .toast.error { background: var(--bad); color: #fff; }

  /* Phone layout: one pane, bottom bar, bigger touch targets. */
  :global(html[data-nav="bottom"]) .window { grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 1fr) auto; }
  :global(html[data-nav="bottom"]) .sidebar { display: none; }
  :global(html[data-nav="bottom"]) .content { padding: calc(14px + env(safe-area-inset-top)) max(14px, env(safe-area-inset-right)) calc(20px + var(--kb, 0px)) max(14px, env(safe-area-inset-left)); }
  :global(html[data-nav="bottom"]) .tabbar { display: flex; justify-content: space-around; border-top: 0.5px solid var(--line-strong); background: var(--sidebar); backdrop-filter: saturate(180%) blur(20px); -webkit-backdrop-filter: saturate(180%) blur(20px); padding: 4px 0 calc(4px + env(safe-area-inset-bottom)); view-transition-name: tabbar; }
  /* The on-screen keyboard covers the bottom bar anyway; hide it so the field stays in view. */
  :global(html[data-nav="bottom"][data-kb]) .tabbar { display: none; }
  .tabbar button { display: grid; justify-items: center; gap: 2px; border: 0; background: none; color: var(--text-3); font-size: 10.5px; padding: 4px 8px; min-width: 56px; min-height: 44px; }
  .tabbar button[aria-current="page"] { color: var(--accent); }
  .tabbar button[aria-current="page"] :global(svg) { animation: pop 380ms var(--ease-spring); }
  :global(html[data-nav="bottom"]:is([data-h="tiny"], [data-h="compact"])) .tabbar span { display: none; }
  :global(html[data-nav="bottom"]) .toast { bottom: calc(80px + env(safe-area-inset-bottom) + var(--kb, 0px)); }
  :global(html[data-nav="bottom"][data-kb]) .toast { bottom: calc(16px + var(--kb, 0px)); }
</style>
