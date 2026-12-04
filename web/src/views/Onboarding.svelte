<script lang="ts">
  // First-run intro. A new vault walks through: welcome, fingerprint/face unlock, about you,
  // connecting banks, picking a budget split, then a short tour. Sample-data vaults (and
  // "Replay intro" in Settings) get just the welcome and the tour.
  import { call } from "../lib/core";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { connectSimplefin, refreshPrices } from "../lib/automation";
  import { biometricAvailable, biometricEnroll, biometricName, kind } from "../lib/platform";
  import { trySample } from "../lib/sample";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "../components/Icon.svelte";

  const short = $derived(!!ui.settings.sample_data || ui.onboardingReplay);
  let bioOk = $state(false);
  biometricAvailable().then((ok) => (bioOk = ok && !localStorage.getItem("fb.bio")));
  const steps = $derived(short ? ["welcome", "tour"] : ["welcome", ...(bioOk ? ["unlock"] : []), "about", "connect", "split", "tour"]);
  let i = $state(0);
  const step = $derived(steps[Math.min(i, steps.length - 1)]);
  // Slide forward or back; no motion when the system asks for less.
  let dir = $state(1);
  const reduce = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
  const slide = { x: () => (reduce ? 0 : dir * 48), duration: reduce ? 0 : 260 };
  let body: HTMLElement | undefined = $state();
  function go(to: number) {
    dir = to >= i ? 1 : -1;
    i = Math.max(0, Math.min(to, steps.length - 1));
    body?.scrollTo({ top: 0 });
  }
  const next = () => go(i + 1);
  const back = () => go(i - 1);

  // ---- unlock ----
  let busy = $state(false);
  async function enrollBio() {
    busy = true;
    try {
      const { token } = await call<{ token: string }>("unlock_token");
      localStorage.setItem("fb.bio", await biometricEnroll(token));
      toast(t("bioOn"));
      next();
    } catch (e: any) {
      if (e?.name !== "NotAllowedError") toast(e?.message ?? String(e), "error");
    } finally {
      busy = false;
      localStorage.setItem("fb.bioAsked", "1");
    }
  }

  // ---- about you ----
  let places = $state<{ states: any[]; cities: any[] }>({ states: [], cities: [] });
  call("places").then((p) => (places = p));
  // Start from what's already saved, so About you never has to be typed twice.
  const saved = ui.settings.profile ?? {};
  let about = $state({
    age: saved.age ? String(saved.age) : "",
    state: saved.state ?? "",
    metro: saved.metro ?? "",
    household: saved.household || 1,
    children: saved.children || 0,
    income: saved.income ? String(saved.income / 100) : "",
  });
  const cities = $derived(places.cities.filter((c) => c.state === about.state));
  $effect(() => {
    if (about.state && !cities.some((c) => c.id === "m:" + about.metro)) about.metro = (cities.find((c) => c.main) ?? cities[0])?.id.slice(2) ?? "";
  });
  async function saveAbout(e: Event) {
    e.preventDefault();
    const prev = ui.settings.profile ?? {};
    const value = {
      ...prev,
      state: about.state,
      metro: about.metro,
      age: Number(about.age) || 0,
      household: Number(about.household) || 1,
      children: Number(about.children) || 0,
      income: Math.round(parseFloat(String(about.income).replace(/[^0-9.]/g, "") || "0") * 100),
    };
    await call("set_setting", { key: "profile", value });
    next();
  }

  // ---- connect ----
  let token = $state("");
  async function connect(e: Event) {
    e.preventDefault();
    busy = true;
    try {
      await connectSimplefin(token);
      toast(t("sf.done"));
      next();
    } catch (err: any) {
      toast(err.message, "error");
    } finally {
      busy = false;
    }
  }

  // ---- split ----
  let presets = $state<any[]>([]);
  let split = $state("50_30_20");
  call("transfers", {}).then((r) => (presets = r.presets));
  async function saveSplit() {
    const p = presets.find((x) => x.id === split);
    if (p) await call("set_setting", { key: "split", value: { needs: p.needs, wants: p.wants, save: p.save } });
    next();
  }

  // ---- finish ----
  let prices = $state(ui.settings.auto_prices !== false);
  let currency = $state(ui.currency);
  const TOUR = [
    ["overview", "home"],
    ["transactions", "activity"],
    ["target", "plan"],
    ["accounts", "wealth"],
    ["sparkle", "insights"],
  ];
  async function finish(openAutomate = false) {
    if (!short) {
      await call("set_setting", { key: "auto_prices", value: prices });
      await call("set_setting", { key: "currency", value: currency });
      ui.currency = currency;
      if (prices) refreshPrices().catch(() => {});
    }
    localStorage.setItem("fb.bioAsked", "1");
    ui.settings = await call("settings");
    ui.onboarding = false;
    ui.onboardingReplay = false;
    if (openAutomate) ui.view = "transfers";
    refresh();
  }
</script>

<div class="screen" role="dialog" aria-modal="true" aria-labelledby="ob-title">
  <header class="top">
    <div class="side">
      {#if i > 0}<button class="btn plain nav" onclick={back}><Icon name="back" />{t("back")}</button>{/if}
    </div>
    <div class="dots" role="progressbar" aria-valuemin="1" aria-valuemax={steps.length} aria-valuenow={i + 1} aria-label={t("ob.stepOf", { n: i + 1, total: steps.length })}>
      {#each steps as s, k (s)}<i class:on={k <= i}></i>{/each}
    </div>
    <div class="side end"><button class="btn plain nav" onclick={() => finish()}>{t("ob.skipAll")}</button></div>
  </header>
  <div class="body" bind:this={body}>
  {#key step}
  <div class="ob" in:fly={{ x: slide.x(), duration: slide.duration, easing: cubicOut, opacity: 0 }}>

    {#if step === "welcome"}
      <span class="badge"><Icon name="sparkle" size={28} /></span>
      <h1 id="ob-title">{t("ob.welcomeTitle")}</h1>
      <p class="muted">{t(short && ui.settings.sample_data ? "ob.welcomeSample" : "ob.welcomeText")}</p>
      <ul class="points">
        <li><Icon name="lock" /><span><b>{t("ob.p1")}</b> {t("ob.p1t")}</span></li>
        <li><Icon name="sync" /><span><b>{t("ob.p2")}</b> {t("ob.p2t")}</span></li>
        <li><Icon name="target" /><span><b>{t("ob.p3")}</b> {t("ob.p3t")}</span></li>
      </ul>
      <button class="btn primary big" onclick={next}>{t(short ? "ob.next" : "ob.letsGo")}</button>
      {#if !short && ui.settings.can_try_sample}<button class="btn plain" onclick={trySample}>{t("ob.trySample")}</button>{/if}
    {:else if step === "unlock"}
      <span class="badge"><Icon name="fingerprint" size={28} /></span>
      <h1 id="ob-title">{t("bio.title", { name: biometricName() })}</h1>
      <p class="muted">{t("bio.text")}</p>
      <button class="btn primary big" onclick={enrollBio} disabled={busy}>{t("bio.turnOn", { name: biometricName() })}</button>
      <button class="btn plain" onclick={() => { localStorage.setItem("fb.bioAsked", "1"); next(); }}>{t("bio.notNow")}</button>
    {:else if step === "about"}
      <span class="badge"><Icon name="user" size={28} /></span>
      <h1 id="ob-title">{t("ob.aboutTitle")}</h1>
      <p class="muted">{t("ob.aboutText")}</p>
      <form class="stack" onsubmit={saveAbout}>
        <div class="two">
          <label class="field"><span>{t("prof.state")}</span><select bind:value={about.state}><option value="">{t("prof.choose")}</option>{#each places.states as st (st.code)}<option value={st.code}>{st.name}</option>{/each}</select></label>
          <label class="field"><span>{t("prof.metro")}</span><select bind:value={about.metro} disabled={!about.state}>{#each cities as c (c.id)}<option value={c.id.slice(2)}>{c.name}</option>{/each}<option value="">{t("prof.elsewhere")}</option></select></label>
        </div>
        <div class="three">
          <label class="field"><span>{t("prof.age")}</span><input type="number" min="14" max="110" inputmode="numeric" bind:value={about.age} /></label>
          <label class="field"><span>{t("prof.household")}</span><input type="number" min="1" bind:value={about.household} /></label>
          <label class="field"><span>{t("prof.children")}</span><input type="number" min="0" bind:value={about.children} /></label>
        </div>
        <label class="field"><span>{t("prof.income")}</span><input type="text" inputmode="decimal" bind:value={about.income} placeholder={t("prof.incomeHint")} /></label>
        <p class="faint small">{t("prof.privacy")}</p>
        <button class="btn primary big">{t("ob.next")}</button>
      </form>
      <button class="btn plain" onclick={next}>{t("ob.skip")}</button>
    {:else if step === "connect"}
      <span class="badge"><Icon name="bank" size={28} /></span>
      <h1 id="ob-title">{t("ob.connectTitle")}</h1>
      <p class="muted">{t("ob.connectText")}</p>
      <ol class="steps"><li>{@html t("sf.step1")}</li><li>{t("sf.step2")}</li><li>{t("sf.step3")}</li></ol>
      <form class="stack" onsubmit={connect}>
        <input class="big" type="password" placeholder={t("sf.token")} bind:value={token} aria-label={t("sf.token")} autocomplete="off" />
        <button class="btn primary big" disabled={!token || busy}>{busy ? t("connecting") : t("connect")}</button>
      </form>
      {#if kind === "web"}<p class="warn small">{t("sf.webNote")}</p>{/if}
      <p class="faint small">{t("ob.connectLater")}</p>
      <button class="btn plain" onclick={next}>{t("ob.skipBank")}</button>
    {:else if step === "split"}
      <span class="badge"><Icon name="piggy" size={28} /></span>
      <h1 id="ob-title">{t("ob.splitTitle")}</h1>
      <p class="muted">{t("ob.splitText")}</p>
      <div class="choices" role="radiogroup" aria-label={t("ob.splitTitle")}>
        {#each presets as p (p.id)}
          <label class="choice" class:on={split === p.id}><input type="radio" name="split" value={p.id} bind:group={split} /><span><b>{p.name}</b><small>{p.about}</small></span></label>
        {/each}
      </div>
      <button class="btn primary big" onclick={saveSplit}>{t("ob.next")}</button>
    {:else}
      <span class="badge"><Icon name="check" size={28} /></span>
      <h1 id="ob-title">{t("ob.tourTitle")}</h1>
      <ul class="tour">
        {#each TOUR as [icon, id] (id)}<li><span class="ti"><Icon name={icon} size={18} /></span><span><b>{t("sec." + id)}</b><small>{t("ob.tour." + id)}</small></span></li>{/each}
      </ul>
      {#if !short}
        <label class="line"><span>{t("prices.auto")}<small>{t("prices.help")}</small></span><input class="switch" type="checkbox" bind:checked={prices} /></label>
        <label class="line"><span>{t("currency")}</span><select bind:value={currency}>{#each ["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL"] as c}<option>{c}</option>{/each}</select></label>
      {/if}
      <button class="btn primary big" onclick={() => finish()}>{t("ob.start")}</button>
      {#if !short}<button class="btn plain" onclick={() => finish(true)}>{t("ob.openAutomate")}</button>{/if}
    {/if}
  </div>
  {/key}
  </div>
</div>

<style>
  /* Full screen on every device: a top bar (Back, progress, Skip) and a centered column that scrolls. */
  .screen {
    position: fixed; inset: 0; z-index: 60; display: grid; grid-template-rows: auto minmax(0, 1fr);
    background: radial-gradient(1200px 600px at 20% 0%, color-mix(in srgb, var(--accent) 14%, transparent), transparent),
      radial-gradient(900px 500px at 100% 100%, color-mix(in srgb, var(--series-3) 12%, transparent), transparent), var(--bg);
    padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
  }
  .top { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 8px; padding: 10px 14px; }
  .side { display: flex; min-width: 0; }
  .side.end { justify-content: flex-end; }
  .nav { font-size: 14px; padding: 0 8px; height: 34px; gap: 4px; }
  .dots { display: flex; gap: 6px; }
  .dots i { width: 24px; height: 4px; border-radius: 2px; background: var(--track); transition: background-color 0.3s; }
  .dots i.on { background: var(--accent); }
  .body { overflow-y: auto; overflow-x: hidden; display: grid; padding: 8px 20px 32px; }
  .ob { width: min(520px, 100%); margin: auto; display: grid; gap: 14px; grid-template-columns: minmax(0, 1fr); padding: 12px 0 24px; }
  @media (prefers-reduced-motion: reduce) { .dots i { transition: none; } }
  .badge { display: grid; place-items: center; width: 52px; height: 52px; border-radius: 14px; background: var(--accent-soft); color: var(--accent); }
  h1 { margin: 0; font-size: 22px; }
  p { margin: 0; }
  .small { font-size: 12px; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .three { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .steps { margin: 0; padding-left: 18px; color: var(--text-2); display: grid; gap: 4px; }
  .points, .tour { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  .points li { display: grid; grid-template-columns: 20px 1fr; gap: 10px; align-items: start; line-height: 1.45; }
  .points :global(svg) { color: var(--accent); margin-top: 2px; }
  .tour li { display: grid; grid-template-columns: 34px 1fr; gap: 10px; align-items: center; }
  .tour span:last-child, .choice span { display: grid; gap: 1px; }
  .tour small, .choice small { color: var(--text-2); font-size: 12.5px; line-height: 1.35; }
  .ti { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 9px; background: var(--track); color: var(--text-2); }
  .choices { display: grid; gap: 6px; }
  .choice { display: grid; grid-template-columns: 18px 1fr; gap: 10px; align-items: start; padding: 10px 12px; border-radius: 10px; border: 0.5px solid var(--line); cursor: pointer; }
  .choice.on { border-color: var(--accent); box-shadow: 0 0 0 1.5px var(--accent) inset; background: var(--accent-soft); }
  .choice input { margin-top: 3px; }
  .line { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  .line span { display: grid; }
  .line small { color: var(--text-2); font-size: 11.5px; }
  @media (max-width: 420px) {
    .body { padding: 4px 16px 24px; }
    .nav { padding: 0 4px; }
    .dots i { width: 16px; }
    .two, .three { grid-template-columns: 1fr 1fr; }
  }
</style>
