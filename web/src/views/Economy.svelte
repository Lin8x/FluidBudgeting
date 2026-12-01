<script lang="ts">
  import { heat, toneColor, toneWeight } from "../lib/tone";
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import Icon from "../components/Icon.svelte";

  let e = $state<any>(null);
  let salary = $state("");
  let assume = $state<Record<string, number>>({});
  let fit = $state<"all" | "likely">("all");
  const verdictTone: Record<string, string> = { comfortable: "good", okay: "good", tight: "warn", short: "bad" };
  const pct1 = (x: number | null | undefined) => (x == null ? "–" : `${x.toFixed(1)}%`);

  async function load() {
    const s = Math.round(parseFloat(salary.replace(/[^0-9.]/g, "")) * 100);
    e = await call("economy", s > 0 ? { salary: s } : {});
    assume = { ...e.projections.assumptions };
  }
  $effect(() => {
    ui.rev;
    load();
  });
  async function saveAssumptions(ev: Event) {
    ev.preventDefault();
    const changed: Record<string, number> = {};
    for (const [k, v] of Object.entries(assume)) if (Number(v) !== e.projections.defaults[k]) changed[k] = Number(v);
    await call("set_setting", { key: "inflation_assumptions", value: changed });
    toast(t("saved"));
    refresh();
  }
  async function resetAssumptions() {
    await call("set_setting", { key: "inflation_assumptions", value: {} });
    refresh();
  }
  const benefits = $derived(e ? e.benefits.filter((b: any) => fit === "all" || b.fit === "likely") : []);
</script>

<header class="vh">
  <h1>{t("nav.economy")}</h1>
  <span class="spacer"></span>
  <form class="row" onsubmit={(ev) => { ev.preventDefault(); load(); }}>
    <input type="text" inputmode="decimal" placeholder={t("econ.trySalary")} aria-label={t("econ.trySalary")} bind:value={salary} />
    <button class="btn">{t("econ.check")}</button>
  </form>
</header>

{#if e}
  {#if !e.profile.state}
    <p class="banner row"><Icon name="user" /> {t("econ.needProfile")} <button class="btn plain" onclick={() => { ui.settingsSection = "profile"; ui.view = "settings"; }}>{t("dash.profile")}</button></p>
  {/if}
  <div class="grid cols-2">
    <section class="card" aria-labelledby="sv">
      <header><h3 id="sv">{t("econ.survive")}</h3>{#if e.survivability}<span class="chip {verdictTone[e.survivability.verdict]}">{t("verdict." + e.survivability.verdict)}</span>{/if}</header>
      {#if e.survivability}
        {@const sv = e.survivability}
        <p class="muted small">{t("econ.surviveFor", { gross: money(sv.gross, { compact: true }), net: money(sv.take_home.monthly, { cents: false }), source: t("dash.source." + e.income.source) })}</p>
        <div class="tscroll"><table class="data">
          <thead><tr><th>{t("econ.line")}</th><th class="r">{t("econ.average")}</th><th class="r">{t("econ.higher")}</th></tr></thead>
          <tbody>
            {#each sv.lines as l}<tr><td>{l.name}</td><td class="r num">{money(l.average, { cents: false })}</td><td class="r num">{money(l.high, { cents: false })}</td></tr>{/each}
            <tr class="tot"><td>{t("econ.totalMo")}</td><td class="r num">{money(sv.average, { cents: false })}</td><td class="r num">{money(sv.high, { cents: false })}</td></tr>
            <tr><td>{t("econ.leftOver")}</td><td class="r num {sv.left_average < 0 ? 'bad' : 'good'}">{money(sv.left_average, { cents: false, sign: true })}</td><td class="r num {sv.left_high < 0 ? 'bad' : 'good'}">{money(sv.left_high, { cents: false, sign: true })}</td></tr>
          </tbody>
        </table></div>
        <p class="small">{t("econ.needed", { avg: money(sv.needed_gross, { compact: true }), high: money(sv.needed_gross_high, { compact: true }) })}</p>
        <p class="faint small">{t("econ.costNote")}</p>
      {:else}<p class="empty">{t("econ.noIncome")}</p>{/if}
    </section>

    <section class="card" aria-labelledby="sl">
      <header><h3 id="sl">{t("econ.salary")}</h3></header>
      {#if e.salary?.occupation}
        {@const s = e.salary}
        <div class="hero num">{money(s.local_median, { compact: true })}</div>
        <p class="muted small">{t("econ.medianFor", { job: s.occupation, place: e.profile.state || t("econ.us") })}</p>
        <div class="range" aria-hidden="true">
          {#if e.income.gross_yearly > 0}<i style:left="{Math.max(0, Math.min(100, ((e.income.gross_yearly - s.low) / Math.max(1, s.high - s.low)) * 100))}%"></i>{/if}
        </div>
        <div class="row small faint"><span>{t("econ.low")} {money(s.low, { compact: true })}</span><span class="spacer"></span><span>{t("econ.high")} {money(s.high, { compact: true })}</span></div>
        {#if e.income.gross_yearly > 0}
          {@const diff = e.income.gross_yearly - s.local_median}
          <p class="small">{diff >= 0 ? t("econ.above", { amount: money(diff, { compact: true }) }) : t("econ.below", { amount: money(-diff, { compact: true }) })}</p>
        {/if}
        <p class="faint small">{t("econ.usMedian", { amount: money(s.us_median, { compact: true }) })} · {s.source}</p>
      {:else}<p class="empty">{t("dash.addJob")}</p>{/if}
      <p class="small muted">{t("econ.poverty", { amount: money(Math.round(e.poverty_line * 100), { compact: true }), n: Math.max(1, e.profile.household) })}</p>
    </section>

    <section class="card span2" aria-labelledby="inf">
      <header><h3 id="inf">{t("econ.inflationNow")}</h3><span class="faint small">{t("dash.yearOver", { month: e.inflation.as_of })}</span></header>
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("econ.area")}</th><th class="r">{t("infl.all")}</th><th class="r">{t("infl.food")}</th><th class="r">{t("infl.shelter")}</th><th class="r">{t("infl.energy")}</th><th class="r">{t("infl.core")}</th></tr></thead>
        <tbody>
          {#each e.inflation.areas as a}
            <tr class:mine={a.id === e.local.id}><td><button class="linkish" onclick={() => openExternal(a.source)}>{a.name}</button>{#if a.month !== e.inflation.as_of} <span class="faint small">({a.month})</span>{/if}</td>
              {#each [a.all, a.food, a.shelter, a.energy, a.core] as x}<td class="r num heat" style:background={heat(x - 2.5, 15, false)}>{pct1(x)}</td>{/each}</tr>
          {/each}
        </tbody>
      </table></div>
      <p class="faint small">{e.inflation.note}</p>
    </section>

    <section class="card" aria-labelledby="det">
      <header><h3 id="det">{t("econ.detail")}</h3></header>
      <ul class="list compact">
        {#each e.inflation.us_detail as c}
          <li><span class="grow">{c.name}</span><span class="num" style:color={toneColor(c.pct - 2.5, 12, false)} style:font-weight={toneWeight(c.pct - 2.5, 12)}>{c.pct > 0 ? "+" : ""}{pct1(c.pct)}</span></li>
        {/each}
      </ul>
    </section>

    <section class="card" aria-labelledby="as">
      <header><h3 id="as">{t("econ.assumptions")}</h3><button class="btn plain" onclick={resetAssumptions}>{t("econ.reset")}</button></header>
      <p class="muted small">{t("econ.assumeHelp")}</p>
      <form onsubmit={saveAssumptions} class="stack">
        <div class="assume">
          {#each Object.keys(assume) as k}
            <label class="field"><span>{t("assume." + k)}</span><input type="number" step="0.1" min="-10" max="30" bind:value={assume[k]} /></label>
          {/each}
        </div>
        <div><button class="btn primary">{t("save")}</button></div>
      </form>
    </section>

    <section class="card span2" aria-labelledby="dv">
      <header><h3 id="dv">{t("econ.dollar")}</h3></header>
      <p class="muted small">{t("econ.dollarHelp", { rate: pct1(e.projections.assumptions.all) })}</p>
      <div class="dollars">
        {#each e.projections.dollar as x}
          <div class="kpi"><span class="label">{t("econ.inYears", { n: x.years })}</span><span class="value num">{x.value}¢</span></div>
        {/each}
      </div>
      {#if e.projections.yours.length}
        <h4>{t("econ.yourCosts")}</h4>
        <div class="tscroll"><table class="data">
          <thead><tr><th>{t("category")}</th><th class="r">{t("econ.now")}</th>{#each e.projections.years as y}<th class="r">{t("econ.yearsShort", { n: y })}</th>{/each}</tr></thead>
          <tbody>
            {#each e.projections.yours as c}
              <tr><td><span class="dot" style:background={c.color}></span>{c.name} <span class="faint small">{pct1(c.pct)}</span></td><td class="r num">{money(c.monthly, { compact: true })}</td>{#each c.later as v}<td class="r num">{money(v, { compact: true })}</td>{/each}</tr>
            {/each}
            <tr class="tot"><td>{t("econ.totalMo")}</td><td class="r num">{money(e.projections.yours_total.now, { compact: true })}</td>{#each e.projections.yours_total.later as v}<td class="r num">{money(v, { compact: true })}</td>{/each}</tr>
          </tbody>
        </table></div>
      {/if}
    </section>

    <section class="card span2" aria-labelledby="pr">
      <header><h3 id="pr">{t("econ.prices")}</h3></header>
      <div class="scroll">
        <table class="data">
          <thead><tr><th>{t("econ.item")}</th><th class="r">{t("econ.rate")}</th><th class="r">{t("econ.now")}</th>{#each e.projections.years as y}<th class="r">{t("econ.yearsShort", { n: y })}</th>{/each}</tr></thead>
          <tbody>
            {#each e.projections.prices as p}
              <tr><td>{p.name}</td><td class="r num faint">{pct1(p.pct)}</td><td class="r num">{money(p.now, { compact: p.now >= 100000 })}</td>{#each p.later as x}<td class="r num">{money(x.amount, { compact: x.amount >= 100000 })}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>

    <section class="card span2" aria-labelledby="bn">
      <header><h3 id="bn"><Icon name="gift" /> {t("econ.benefits")}</h3>
        <div class="seg"><button aria-pressed={fit === "all"} onclick={() => (fit = "all")}>{t("econ.all")}</button><button aria-pressed={fit === "likely"} onclick={() => (fit = "likely")}>{t("econ.likely")}</button></div>
      </header>
      <p class="muted small">{t("econ.benefitsHelp")}</p>
      {#if benefits.length}
        <ul class="list">
          {#each benefits as b (b.id)}
            <li class="top">
              <span class="grow"><div class="title wrap">{b.name} <span class="chip {b.fit === 'likely' ? 'good' : ''}">{t("fit." + b.fit)}</span> <span class="chip">{b.scope === "US" ? t("econ.federal") : b.scope}</span></div>
                <div class="sub">{b.what}</div><div class="sub faint">{b.why}</div></span>
              <button class="btn plain" onclick={() => openExternal(b.url)}><Icon name="open" />{t("econ.apply")}</button>
            </li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("econ.noBenefits")}</p>{/if}
    </section>
  </div>
{/if}

<style>
  .span2 { grid-column: 1 / -1; }
  p { margin: 4px 0; }
  .small { font-size: 11.5px; }
  .banner { background: var(--accent-soft); border-radius: 10px; padding: 8px 12px; margin: 0 0 14px; }
  .tot td { font-weight: 650; }
  tr.mine td { background: var(--accent-soft); }
  .linkish { all: unset; cursor: pointer; }
  .linkish:hover { text-decoration: underline; }
  .linkish:focus-visible { outline: 2px solid var(--accent); }
  .range { position: relative; height: 8px; border-radius: 4px; background: linear-gradient(90deg, var(--track), var(--accent-soft), var(--track)); margin: 12px 0 4px; }
  .range i { position: absolute; top: -4px; width: 4px; height: 16px; border-radius: 2px; background: var(--accent); transform: translateX(-2px); }
  .assume { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 8px; }
  .dollars { display: flex; flex-wrap: wrap; gap: 18px; margin: 8px 0 12px; }
  h4 { margin: 10px 0 4px; font-size: 13px; }
  .dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; }
  .scroll { overflow-x: auto; }
  li.top { align-items: flex-start; }
  .title.wrap { white-space: normal; font-weight: 600; }
  input[type="text"] { width: 170px; }
</style>
