<script lang="ts">
  // First-run intro, built from the approved mockup in mockups/onboarding-motion.
  // A full screen with the step on the left and a live picture of what it does on the right.
  // A new vault walks through: welcome, fingerprint/face unlock, about you, bringing in money,
  // the pay split, a first goal, then a guided tour of the app (components/Tour.svelte).
  // Sample-data vaults (and "Replay intro" in Settings) get just the welcome and the tour.
  import { call } from "../lib/core";
  import { t } from "../lib/i18n";
  import { money, today } from "../lib/format";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { connectSimplefin, refreshPrices } from "../lib/automation";
  import { biometricAvailable, biometricEnroll, biometricName, kind, pickFile } from "../lib/platform";
  import { confettiAt } from "../lib/motion";
  import Icon from "../components/Icon.svelte";
  import ObPicture from "../components/ObPicture.svelte";

  type Step = "welcome" | "unlock" | "about" | "connect" | "split" | "goal" | "done";
  const short = !!(ui.settings.sample_data || ui.onboardingReplay);
  let bioOk = $state(false);
  biometricAvailable().then((ok) => (bioOk = ok && !localStorage.getItem("fb.bio")));
  const steps = $derived<Step[]>(short ? ["welcome", "done"] : ["welcome", ...(bioOk ? (["unlock"] as Step[]) : []), "about", "connect", "split", "goal", "done"]);
  let i = $state(0);
  let dir = $state<"fwd" | "back">("fwd");
  const step = $derived(steps[Math.min(i, steps.length - 1)]);
  const touch = typeof matchMedia === "function" && matchMedia("(pointer: coarse)").matches;
  let busy = $state(false);

  function next() {
    dir = "fwd";
    if (i >= steps.length - 1) return finish(true);
    i++;
  }
  function back() {
    if (!i) return;
    dir = "back";
    i--;
  }

  // ---- unlock ----
  let bioOn = $state(false);
  async function enrollBio() {
    busy = true;
    try {
      const { token } = await call<{ token: string }>("unlock_token");
      localStorage.setItem("fb.bio", await biometricEnroll(token));
      bioOn = true;
      setTimeout(() => step === "unlock" && next(), 1100);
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
  const prev = ui.settings.profile ?? {};
  let about = $state({
    age: prev.age ? String(prev.age) : "",
    state: prev.state ?? "",
    metro: prev.metro ?? "",
    household: prev.household || 1,
    children: prev.children || 0,
    income: prev.income ? String(prev.income / 100) : "",
  });
  let ageError = $state("");
  const cities = $derived(places.cities.filter((c) => c.state === about.state));
  // Picking a state picks its largest city; "Somewhere else in the state" stays a choice.
  function pickState() {
    const list = places.cities.filter((c) => c.state === about.state);
    about.metro = (list.find((c) => c.main) ?? list[0])?.id.slice(2) ?? "";
  }
  function profileValue() {
    return {
      ...prev,
      state: about.state,
      metro: about.metro,
      age: Number(about.age) || 0,
      household: Number(about.household) || 1,
      children: Number(about.children) || 0,
      income: Math.round(parseFloat(String(about.income).replace(/[^0-9.]/g, "") || "0") * 100),
    };
  }
  // What the answers unlock, worked out by the core as you type (nothing is saved yet).
  let preview = $state<any>(null);
  $effect(() => {
    const profile = profileValue();
    const id = setTimeout(() => call("onboarding_preview", { profile }).then((p) => (preview = p)).catch(() => {}), 150);
    return () => clearTimeout(id);
  });
  async function saveAbout(e?: Event) {
    e?.preventDefault();
    const age = Number(about.age);
    ageError = about.age !== "" && (!Number.isInteger(age) || age < 14 || age > 110) ? t("ob.ageError") : "";
    if (ageError) {
      (document.getElementById("ob-age") as HTMLInputElement | null)?.focus();
      return;
    }
    await call("set_setting", { key: "profile", value: profileValue() });
    next();
  }

  // ---- bring in your money ----
  let via = $state<"simplefin" | "file" | "hand">(kind === "web" ? "file" : "simplefin");
  let conn = $state<"idle" | "busy" | "done" | "error">("idle");
  let connError = $state("");
  let token = $state("");
  let fileName = $state("");
  let imported = $state(0);
  let accounts = $state<any[]>([]);
  let dragging = $state(false);
  async function loadAccounts() {
    accounts = (await call<any[]>("list", { kind: "account" })).filter((a) => !a.archived).slice(0, 4);
  }
  async function connect(e: Event) {
    e.preventDefault();
    conn = "busy";
    try {
      await connectSimplefin(token);
      await loadAccounts();
      conn = "done";
    } catch (err: any) {
      connError = err?.message ?? String(err);
      conn = "error";
    }
  }
  async function importFile(f: File | undefined) {
    if (!f) return;
    fileName = f.name;
    conn = "busy";
    try {
      const text = await f.text();
      const acc = (await call<{ id: string }>("put", { kind: "account", value: { name: f.name.replace(/\.\w+$/, ""), kind: "checking", currency: ui.currency } })).id;
      const r = await call<{ added: number }>("import", { account: acc, text, options: { day_first: false, negate: false } });
      imported = r.added;
      await loadAccounts();
      conn = "done";
    } catch (err: any) {
      connError = err?.message ?? String(err);
      conn = "error";
    }
  }
  function choose(v: typeof via) {
    via = v;
    conn = "idle";
    connError = "";
  }

  // ---- split ----
  let presets = $state<any[]>([]);
  let split = $state("50_30_20");
  let custom = $state({ needs: 55, wants: 25 });
  call("transfers", {}).then((r) => (presets = r.presets));
  const mix = $derived.by(() => {
    if (split === "custom") return { needs: custom.needs, wants: custom.wants, save: 100 - custom.needs - custom.wants };
    const p = presets.find((x) => x.id === split);
    return p ? { needs: p.needs, wants: p.wants, save: p.save } : { needs: 50, wants: 30, save: 20 };
  });
  $effect(() => {
    if (custom.wants > 100 - custom.needs) custom.wants = 100 - custom.needs;
  });
  async function saveSplit() {
    await call("set_setting", { key: "split", value: mix });
    next();
  }

  // ---- first goal ----
  const GOALS = [
    { id: "emergency", icon: "piggy", kind: "save" },
    { id: "card", icon: "card", kind: "pay_off" },
    { id: "house", icon: "house", kind: "save" },
    { id: "trip", icon: "globe", kind: "save" },
    { id: "retire", icon: "trend", kind: "invest" },
    { id: "none", icon: "close", kind: "" },
  ];
  let goal = $state("emergency");
  let goalTarget = $state("");
  let debt = $state(0);
  const takeHome = $derived<number>(preview?.take_home ?? 0);
  const saveMonthly = $derived(Math.round((takeHome * mix.save) / 100));
  function suggest(id: string): number {
    const needs = (takeHome * mix.needs) / 100;
    const income = profileValue().income;
    const v = { emergency: needs ? needs * 3 : 500000, card: debt, house: 4000000, trip: 300000, retire: income || 1000000 }[id] ?? 0;
    return Math.round(v / 10000) * 10000 || v;
  }
  function pickGoal(id: string) {
    goal = id;
    const s = suggest(id);
    goalTarget = s ? String(s / 100) : "";
  }
  $effect(() => {
    if (step === "goal" && !goalTarget && goal !== "none") {
      call<any>("debts").then((d) => {
        debt = d.total ?? 0;
        pickGoal(goal);
      });
    }
  });
  const targetMinor = $derived(Math.round(parseFloat(goalTarget.replace(/[^0-9.]/g, "") || "0") * 100));
  async function saveGoal() {
    const g = GOALS.find((x) => x.id === goal)!;
    if (g.kind && targetMinor > 0) {
      const value: any = { name: t("ob.goal." + g.id), kind: g.kind, target: targetMinor, created: today(), category: "", account: "", cut_pct: 0, due: "" };
      if (g.kind === "pay_off") value.start = debt || targetMinor;
      await call("put", { kind: "goal", value });
    }
    next();
  }

  // ---- finish ----
  let prices = $state(ui.settings.auto_prices !== false);
  let currency = $state(ui.currency);
  let doneMark = $state<HTMLElement>();
  $effect(() => {
    if (step === "done" && doneMark) setTimeout(() => confettiAt(doneMark), 350);
  });
  const summary = $derived(
    short
      ? [t("ob.sumSample")]
      : [
          bioOn && t("ob.sumBio", { name: biometricName() }),
          conn === "done" && (via === "file" ? t("ob.sumImported", { n: imported }) : t("ob.sumAccounts", { n: accounts.length })),
          via === "hand" && t("ob.sumHand"),
          t("ob.sumSplit", { split: `${mix.needs}/${mix.wants}/${mix.save}` }),
          goal !== "none" && targetMinor > 0 && t("ob.sumGoal", { goal: t("ob.goal." + goal) }),
          preview?.place,
        ].filter(Boolean) as string[],
  );
  async function finish(tour: boolean, openAutomate = false) {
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
    ui.view = openAutomate ? "transfers" : "overview";
    ui.tour = tour && !openAutomate;
    refresh();
  }

  // Enter continues; Alt+Left goes back. On touch screens, swipe right to go back.
  function primary() {
    (document.querySelector(".ob-foot .btn.primary:not(:disabled)") as HTMLButtonElement | null)?.click();
  }
  function keys(e: KeyboardEvent) {
    if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      back();
    } else if (e.key === "Enter" && !(e.target as HTMLElement).closest("button, input, select, textarea, a")) {
      e.preventDefault();
      primary();
    }
  }
  let sx = 0, sy = 0;
  function tstart(e: TouchEvent) {
    sx = e.touches[0].clientX;
    sy = e.touches[0].clientY;
  }
  function tend(e: TouchEvent) {
    const dx = e.changedTouches[0].clientX - sx, dy = e.changedTouches[0].clientY - sy;
    if (Math.abs(dx) > 70 && Math.abs(dx) > Math.abs(dy) * 1.5 && dx > 0) back();
  }
  const pic = $derived({ step, short, bio: { busy, on: bioOn, name: biometricName() }, preview, via, conn, accounts, mix, takeHome, goal, targetMinor, saveMonthly, summary });
</script>

<svelte:window onkeydown={keys} />

<div class="ob" role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="ob-title" ontouchstart={tstart} ontouchend={tend}>
  <section class="left">
    <div class="top">
      <button class="btn back" onclick={back} aria-label={t("back")} style:visibility={i ? "visible" : "hidden"}><Icon name="back" /></button>
      <div class="prog">
        <div class="track" role="progressbar" aria-valuemin={1} aria-valuemax={steps.length} aria-valuenow={i + 1} aria-label={t("ob.stepOf", { n: i + 1, total: steps.length })}><i style:width="{((i + 1) / steps.length) * 100}%"></i></div>
        <span class="faint small">{t("ob.stepOf", { n: i + 1, total: steps.length })} · {t("ob.name." + step, { name: biometricName() })}</span>
      </div>
      <button class="btn plain skip" onclick={() => finish(false)}>{t("ob.skipAll")}</button>
    </div>

    <div class="body">
      {#key step}
        <div class="pane" class:fromback={dir === "back"}>
          {#if step === "welcome"}
            <span class="badge"><Icon name="sparkle" size={26} /></span>
            <h1 id="ob-title">{t("ob.welcomeTitle")}</h1>
            <p class="lede">{t(short && ui.settings.sample_data ? "ob.welcomeSample" : "ob.welcomeText")}</p>
            <ul class="points">
              <li><span class="pi"><Icon name="lock" /></span><span><b>{t("ob.p1")}</b> {t("ob.p1t")}</span></li>
              <li><span class="pi"><Icon name="sync" /></span><span><b>{t("ob.p2")}</b> {t("ob.p2t")}</span></li>
              <li><span class="pi"><Icon name="target" /></span><span><b>{t("ob.p3")}</b> {t("ob.p3t")}</span></li>
            </ul>
          {:else if step === "unlock"}
            <span class="badge"><Icon name="fingerprint" size={26} /></span>
            <h1 id="ob-title">{t("bio.title", { name: biometricName() })}</h1>
            <p class="lede">{t("bio.text")}</p>
            <p class="faint small">{bioOn ? t("ob.bioOn", { name: biometricName() }) : t("ob.bioLater")}</p>
          {:else if step === "about"}
            <span class="badge"><Icon name="user" size={26} /></span>
            <h1 id="ob-title">{t("ob.aboutTitle")}</h1>
            <p class="lede">{t("ob.aboutText")}</p>
            <form class="stack" onsubmit={saveAbout} novalidate>
              <div class="two">
                <label class="field"><span>{t("prof.state")}</span><select bind:value={about.state} onchange={pickState}><option value="">{t("prof.choose")}</option>{#each places.states as st (st.code)}<option value={st.code}>{st.name}</option>{/each}</select></label>
                <label class="field"><span>{t("prof.metro")}</span><select bind:value={about.metro} disabled={!about.state}>{#each cities as c (c.id)}<option value={c.id.slice(2)}>{c.name}</option>{/each}<option value="">{t("prof.elsewhere")}</option></select></label>
              </div>
              <div class="three">
                <label class="field"><span>{t("prof.age")}</span><input id="ob-age" type="text" inputmode="numeric" bind:value={about.age} oninput={() => (ageError = "")} aria-invalid={!!ageError} aria-describedby="ob-age-err" />{#if ageError}<span class="field-error" id="ob-age-err">{ageError}</span>{/if}</label>
                <label class="field"><span>{t("prof.household")}</span><input type="number" min="1" bind:value={about.household} /></label>
                <label class="field"><span>{t("prof.children")}</span><input type="number" min="0" bind:value={about.children} /></label>
              </div>
              <label class="field"><span>{t("prof.income")}</span><input type="text" inputmode="decimal" bind:value={about.income} placeholder={t("prof.incomeHint")} /></label>
              <p class="faint small">{t("prof.privacy")}</p>
              <button hidden aria-label={t("ob.next")}></button>
            </form>
          {:else if step === "connect"}
            <span class="badge"><Icon name="bank" size={26} /></span>
            <h1 id="ob-title">{t("ob.connectTitle")}</h1>
            <p class="lede">{t("ob.connectText")}</p>
            <div class="choices" role="radiogroup" aria-label={t("ob.connectTitle")}>
              {#each [["simplefin", "sync"], ["file", "import"], ["hand", "edit"]] as [v, ic] (v)}
                <label class="choice" class:on={via === v}>
                  <input type="radio" name="via" value={v} checked={via === v} onchange={() => choose(v as typeof via)} />
                  <span><b>{t("ob.via." + v)}</b><small>{t("ob.via." + v + "Text")}</small></span>
                  <span class="ci"><Icon name={ic} size={20} /></span>
                </label>
              {/each}
            </div>
            {#if conn === "done"}
              <p class="good row"><Icon name="check" />{via === "file" ? t("ob.importedN", { n: imported, file: fileName }) : t("ob.connectedN", { n: accounts.length })}</p>
            {:else if via === "simplefin"}
              <ol class="steps"><li>{@html t("sf.step1")}</li><li>{t("sf.step2")}</li><li>{t("sf.step3")}</li></ol>
              <form class="stack" onsubmit={connect}>
                <input class="big" type="password" placeholder={t("sf.token")} bind:value={token} oninput={() => conn === "error" && (conn = "idle")} aria-label={t("sf.token")} aria-invalid={conn === "error"} autocomplete="off" />
                {#if conn === "error"}<div class="err" role="alert"><Icon name="warn" /><span>{connError}</span></div>{/if}
                <button class="btn primary" disabled={!token || conn === "busy"}>{#if conn === "busy"}<span class="spin"><Icon name="sync" /></span>{t("connecting")}{:else}{t("connect")}{/if}</button>
              </form>
              {#if kind === "web"}<p class="warn small">{t("sf.webNote")}</p>{/if}
            {:else if via === "file"}
              {#if conn === "busy"}
                <p class="muted row"><span class="spin"><Icon name="sync" /></span>{t("ob.reading", { file: fileName })}</p>
              {:else}
                <button class="drop" class:over={dragging} onclick={() => pickFile(".csv,.ofx,.qfx,.qif,.txt").then(importFile)}
                  ondragover={(e) => { e.preventDefault(); dragging = true; }} ondragleave={() => (dragging = false)}
                  ondrop={(e) => { e.preventDefault(); dragging = false; importFile(e.dataTransfer?.files[0]); }}>
                  <Icon name="import" size={24} /><b>{t("ob.dropTitle")}</b><span class="faint small">{t("ob.dropText")}</span>
                </button>
                {#if conn === "error"}<div class="err" role="alert"><Icon name="warn" /><span>{connError}</span></div>{/if}
              {/if}
            {:else}
              <p class="faint">{t("ob.handText")}</p>
            {/if}
          {:else if step === "split"}
            <span class="badge"><Icon name="piggy" size={26} /></span>
            <h1 id="ob-title">{t("ob.splitTitle")}</h1>
            <p class="lede">{t("ob.splitText")}</p>
            <div class="choices" role="radiogroup" aria-label={t("ob.splitTitle")}>
              {#each presets as p (p.id)}
                <label class="choice" class:on={split === p.id}><input type="radio" name="split" value={p.id} bind:group={split} /><span><b>{p.name}</b><small>{p.about}</small></span></label>
              {/each}
              <label class="choice" class:on={split === "custom"}><input type="radio" name="split" value="custom" bind:group={split} /><span><b>{t("ob.custom")}</b><small>{t("ob.customText")}</small></span></label>
            </div>
            {#if split === "custom"}
              <div class="sliders">
                <label><span>{t("ob.needs")}</span><input type="range" min="20" max="80" step="5" bind:value={custom.needs} /><b>{custom.needs}%</b></label>
                <label><span>{t("ob.wants")}</span><input type="range" min="0" max={100 - custom.needs} step="5" bind:value={custom.wants} /><b>{custom.wants}%</b></label>
                <div><span>{t("ob.save")}</span><span class="faint">{t("ob.whatsLeft")}</span><b>{mix.save}%</b></div>
              </div>
            {/if}
          {:else if step === "goal"}
            <span class="badge"><Icon name="flag" size={26} /></span>
            <h1 id="ob-title">{t("ob.goalTitle")}</h1>
            <p class="lede">{t("ob.goalText")}</p>
            <div class="chips" role="radiogroup" aria-label={t("ob.goalTitle")}>
              {#each GOALS as g (g.id)}
                <button class="pick" role="radio" aria-checked={goal === g.id} onclick={() => pickGoal(g.id)}><Icon name={g.icon} />{t("ob.goal." + g.id)}</button>
              {/each}
            </div>
            {#if goal !== "none"}
              <label class="field"><span>{t("ob.goalTarget")}</span><input class="big" type="text" inputmode="decimal" bind:value={goalTarget} /></label>
            {/if}
          {:else}
            <span class="badge good-badge"><Icon name="check" size={26} /></span>
            <h1 id="ob-title">{t("ob.doneTitle")}</h1>
            <p class="lede">{t(short ? "ob.doneSample" : "ob.doneText")}</p>
            {#if !short}
              <label class="line"><span>{t("prices.auto")}<small>{t("prices.help")}</small></span><input class="switch" type="checkbox" bind:checked={prices} /></label>
              <label class="line"><span>{t("currency")}</span><select bind:value={currency}>{#each ["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL"] as c}<option>{c}</option>{/each}</select></label>
            {/if}
          {/if}
        </div>
      {/key}
    </div>

    <div class="ob-foot">
      {#if step === "welcome"}
        <button class="btn primary big" onclick={next}>{short ? t("ob.lookAround") : t("ob.letsGo")}</button>
      {:else if step === "unlock"}
        {#if bioOn}<button class="btn primary big" onclick={next}>{t("ob.next")}</button>
        {:else}<button class="btn primary big" onclick={enrollBio} disabled={busy}>{t("bio.turnOn", { name: biometricName() })}</button>
          <button class="btn plain" onclick={() => { localStorage.setItem("fb.bioAsked", "1"); next(); }}>{t("bio.notNow")}</button>{/if}
      {:else if step === "about"}
        <button class="btn primary big" onclick={() => saveAbout()}>{t("ob.next")}</button>
        <button class="btn plain" onclick={next}>{t("ob.skip")}</button>
      {:else if step === "connect"}
        <button class="btn primary big" onclick={next} disabled={via !== "hand" && conn !== "done"}>{t("ob.next")}</button>
        {#if via !== "hand" && conn !== "done"}<button class="btn plain" onclick={next}>{t("ob.skipBank")}</button>{/if}
      {:else if step === "split"}
        <button class="btn primary big" onclick={saveSplit}>{t("ob.useSplit", { split: `${mix.needs}/${mix.wants}/${mix.save}` })}</button>
      {:else if step === "goal"}
        <button class="btn primary big" onclick={saveGoal}>{goal === "none" ? t("ob.noGoal") : t("ob.next")}</button>
      {:else}
        <button class="btn primary big" onclick={() => finish(true)}>{t("ob.startTour")}</button>
        <button class="btn plain" onclick={() => finish(false, !short)}>{short ? t("ob.skipTour") : t("ob.openAutomate")}</button>
      {/if}
      {#if !touch && step !== "about"}<p class="hint faint">{t("ob.enterHint")}</p>{/if}
    </div>
  </section>

  <section class="right" aria-hidden="true">
    <ObPicture {...pic} bind:mark={doneMark} />
  </section>
</div>

<style>
  .ob { position: fixed; inset: 0; z-index: 60; display: grid; grid-template-columns: minmax(0, 480px) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); background: var(--window); animation: obIn var(--t-slow) var(--ease-out) both; }
  .left { min-height: 0; overflow: hidden; display: grid; grid-template-rows: auto minmax(0, 1fr) auto; padding: calc(22px + env(safe-area-inset-top)) 36px calc(22px + env(safe-area-inset-bottom)); min-width: 0; }
  .top { display: flex; align-items: center; gap: 10px; min-height: 34px; }
  .top .back { width: 34px; height: 34px; padding: 0; }
  .prog { flex: 1; display: grid; gap: 5px; }
  .track { height: 4px; border-radius: 2px; background: var(--track); overflow: hidden; }
  .track i { display: block; height: 100%; background: var(--accent); border-radius: 2px; transition: width var(--t-slow) var(--ease-out); }
  .skip { font-size: 13px; }
  .body { overflow-y: auto; overflow-x: hidden; padding: 24px 2px 8px; }
  .pane { display: grid; gap: 14px; align-content: start; animation: inFwd var(--t-slow) var(--ease-out) both; }
  .pane.fromback { animation-name: inBack; }
  .pane > :global(*) { animation: rise var(--t-slow) var(--ease-out) both; }
  .pane > :global(:nth-child(2)) { animation-delay: 40ms; }
  .pane > :global(:nth-child(3)) { animation-delay: 80ms; }
  .pane > :global(:nth-child(n + 4)) { animation-delay: 120ms; }
  h1 { font-size: 28px; line-height: 1.12; text-wrap: balance; }
  p { margin: 0; }
  .lede { color: var(--text-2); font-size: 15px; line-height: 1.5; }
  .small { font-size: 12px; }
  .badge { display: grid; place-items: center; width: 52px; height: 52px; border-radius: 14px; background: var(--accent-soft); color: var(--accent); }
  .good-badge { background: color-mix(in srgb, var(--good) 14%, transparent); color: var(--good); }
  .points { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
  .points li { display: grid; grid-template-columns: 34px 1fr; gap: 12px; align-items: start; line-height: 1.45; animation: rise var(--t-slow) var(--ease-out) both; }
  .points li:nth-child(2) { animation-delay: 120ms; }
  .points li:nth-child(3) { animation-delay: 240ms; }
  .pi { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 9px; background: var(--accent-soft); color: var(--accent); }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .three { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
  .stack :global(input), .stack :global(select) { height: 38px; font-size: 15px; border-radius: 9px; }
  .steps { margin: 0; padding-left: 18px; color: var(--text-2); display: grid; gap: 4px; font-size: 13px; }
  .choices { display: grid; gap: 8px; }
  .choice { display: grid; grid-template-columns: 18px 1fr auto; gap: 10px; align-items: center; padding: 11px 14px; border-radius: 12px; border: 0.5px solid var(--line-strong); background: var(--card); cursor: pointer; transition: border-color var(--t-fast), box-shadow var(--t-base), background var(--t-base), transform var(--t-fast) var(--ease-out); }
  .choice:hover { transform: translateY(-1px); box-shadow: var(--lift); }
  .choice.on { border-color: var(--accent); box-shadow: 0 0 0 1.5px var(--accent) inset; background: var(--accent-soft); }
  .choice input { margin: 0; accent-color: var(--accent); }
  .choice span:nth-child(2) { display: grid; gap: 1px; }
  .choice small { color: var(--text-2); font-size: 12.5px; line-height: 1.35; }
  .ci { color: var(--accent); }
  .err { display: grid; grid-template-columns: 18px 1fr; gap: 8px; padding: 10px 12px; border-radius: 10px; background: color-mix(in srgb, var(--bad) 12%, transparent); font-size: 13px; animation: shake 360ms var(--ease-out); }
  .err :global(svg) { color: var(--bad); margin-top: 1px; }
  .drop { display: grid; place-items: center; gap: 6px; padding: 22px; border: 1.5px dashed var(--line-strong); border-radius: 12px; background: none; color: var(--text-2); transition: border-color var(--t-fast), background var(--t-fast); }
  .drop.over, .drop:hover { border-color: var(--accent); background: var(--accent-soft); }
  .drop b { color: var(--text); }
  .spin { display: inline-grid; animation: spin 0.9s linear infinite; }
  .sliders { display: grid; gap: 6px; }
  .sliders > * { display: grid; grid-template-columns: 70px 1fr 44px; gap: 10px; align-items: center; font-size: 13px; }
  .sliders input { width: 100%; accent-color: var(--accent); }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .pick { display: inline-flex; align-items: center; gap: 7px; min-height: 40px; padding: 0 14px; border-radius: 99px; border: 0.5px solid var(--line-strong); background: var(--card); font-size: 14px; transition: background var(--t-base), border-color var(--t-base), color var(--t-base), transform var(--t-fast) var(--ease-spring); }
  .pick[aria-checked="true"] { background: var(--accent); border-color: var(--accent); color: var(--on-accent); transform: scale(1.03); }
  .pick:active { transform: scale(0.96); }
  .line { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  .line span { display: grid; }
  .line small { color: var(--text-2); font-size: 11.5px; }
  .ob-foot { display: grid; gap: 4px; padding-top: 12px; }
  .ob-foot .big { height: 44px; font-size: 15px; border-radius: 10px; }
  .hint { text-align: center; font-size: 11.5px; margin: 0; }
  .right { position: relative; overflow: hidden; display: grid; place-items: center; padding: 28px; background: radial-gradient(120% 90% at 70% 10%, color-mix(in srgb, var(--accent) 14%, transparent), transparent 60%), linear-gradient(160deg, color-mix(in srgb, var(--accent) 7%, var(--bg)), color-mix(in srgb, var(--series-3) 9%, var(--bg))); }
  /* Narrow windows stack the picture above the steps; short ones drop the picture so the step
     keeps the height (breakpoints in lib/layout.svelte.ts). */
  :global(html:is([data-layout="phone"], [data-w="compact"])) .ob { grid-template-columns: minmax(0, 1fr); grid-template-rows: 200px minmax(0, 1fr); }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .right { grid-row: 1; padding: calc(10px + env(safe-area-inset-top)) 18px 4px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .left { grid-row: 2; padding: 12px 20px calc(16px + env(safe-area-inset-bottom)); }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .body { padding-top: 14px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) h1 { font-size: 23px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .lede { font-size: 14.5px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .two, :global(html:is([data-layout="phone"], [data-w="compact"])) .three { grid-template-columns: 1fr 1fr; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .ob, :global(html[data-layout="phone"][data-h="compact"]) .ob { grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .right, :global(html[data-layout="phone"][data-h="compact"]) .right { display: none; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .left, :global(html[data-layout="phone"][data-h="compact"]) .left { grid-row: 1; width: min(100%, 640px); justify-self: center; }
  @keyframes obIn { from { opacity: 0; } }
</style>
