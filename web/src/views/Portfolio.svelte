<script lang="ts">
  // A starting portfolio from your profile: the order to save in, a mix of low-cost index
  // funds, how it compares with what you hold, and where steady investing could lead.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh } from "../lib/state.svelte";
  import { toneColor } from "../lib/tone";
  import Md from "../components/Md.svelte";
  import Icon from "../components/Icon.svelte";

  let p = $state<any>(null);
  let have = $state<any>(null);
  let horizon = $state(0);
  $effect(() => {
    ui.rev;
    call("portfolio_plan", horizon ? { horizon } : {}).then((r) => (p = r));
    call("invest", { accounts: [] }).then((r) => (have = r));
  });
  async function setRisk(id: string) {
    await call("set_setting", { key: "risk_profile", value: id });
    refresh();
  }
  function profile() {
    ui.settingsSection = "profile";
    ui.view = "settings";
  }
  const COLORS: Record<string, string> = { us_stock: "var(--series-1)", intl_stock: "var(--series-2)", bond: "var(--series-3, #8a63d2)", cash: "var(--text-3)" };
  const havePct = (asset: string) => have?.mix?.find((m: any) => m.asset === asset)?.pct ?? 0;
</script>

<header class="vh"><h1>{t("nav.portfolio")}</h1>
  <button class="btn" onclick={profile}><Icon name="user" />{t("dash.profile")}</button>
</header>

{#if p}
  <section class="card lead-card">
    <div class="row wrap ctl">
      <div class="seg" role="group" aria-label={t("pf.risk")}>
        {#each p.risks as r (r.id)}<button aria-pressed={p.risk === r.id} onclick={() => setRisk(r.id)}>{r.name}</button>{/each}
      </div>
      <label class="field inline"><span>{t("pf.horizon")}</span>
        <select bind:value={horizon}>
          <option value={0}>{t("pf.retirement")}</option>
          {#each [2, 5, 10, 20] as y}<option value={y}>{t("pf.years", { n: y })}</option>{/each}
        </select>
      </label>
    </div>
    <Md text={p.headline} cls="pf-lead" />
    {#if !p.age_known}<p class="faint small">{t("pf.noAge")} <button class="btn plain inline-btn" onclick={profile}>{t("pf.addAge")}</button></p>{/if}
  </section>

  <div class="grid cols-2">
    <section class="card">
      <header><h3>{t("pf.mix")}</h3></header>
      <div class="stack-bar" role="img" aria-label={p.mix.map((m: any) => `${m.name} ${m.pct}%`).join(", ")}>
        {#each p.mix as m (m.asset)}<i style:flex-grow={m.pct} style:background={COLORS[m.asset]}></i>{/each}
      </div>
      <ul class="list">
        {#each p.mix as m (m.asset)}
          {@const diff = havePct(m.asset) - m.pct}
          <li><span class="dot" style:background={COLORS[m.asset]}></span>
            <span class="grow"><span class="row"><span class="title strong">{m.name}</span><span class="spacer"></span><b class="num">{m.pct}%</b></span>
              <span class="sub">{m.funds.map((f: any) => `${f.symbol} (${f.expense_ratio}%)`).join(" · ")}</span>
              {#if have?.total}<span class="sub">{t("pf.youHave", { pct: havePct(m.asset).toFixed(0) })} <span style:color={toneColor(-Math.abs(diff), 20)}>{diff > 0 ? "+" : ""}{diff.toFixed(0)} {t("pf.pts")}</span></span>{/if}
            </span>
            {#if p.monthly}<span class="num faint">{money(m.monthly, { cents: false })}{t("pf.perMonth")}</span>{/if}
          </li>
        {/each}
      </ul>
      <p class="faint small">{t("pf.tdf", { name: p.target_date.name })}</p>
    </section>

    <section class="card">
      <header><h3>{t("pf.steps")}</h3></header>
      <ol class="steps">
        {#each p.steps as s (s.id)}
          <li class:done={s.done === true} class:todo={s.done === false}>
            <span class="mark" aria-hidden="true">{s.done === true ? "✓" : s.done === false ? "!" : "•"}</span>
            <span><span class="strong">{s.title}</span><Md text={s.detail} cls="sub" /></span>
          </li>
        {/each}
      </ol>
    </section>
  </div>

  <section class="card proj">
    <header><h3>{t("pf.projection")}</h3><span class="faint">{t("pf.projHelp", { ret: p.expected_return, monthly: money(p.monthly, { cents: false }) })}</span></header>
    <div class="tiles">
      {#each p.projection as x (x.years)}
        <div class="tile"><span class="gl">{t("pf.inYears", { n: x.years, age: x.age })}</span><b class="num">{money(x.value, { compact: true })}</b></div>
      {/each}
    </div>
  </section>
  <p class="faint small disc">{p.disclaimer}</p>
{/if}

<style>
  .lead-card { margin-bottom: 16px; }
  .ctl { gap: 12px; align-items: end; margin-bottom: 12px; }
  .ctl .seg { flex-wrap: wrap; max-width: 100%; }
  .field.inline { display: grid; gap: 4px; }
  :global(.pf-lead) { font-size: 17px; line-height: 1.5; margin: 0; }
  .inline-btn { padding: 0; }
  .stack-bar { display: flex; gap: 2px; height: 14px; margin: 4px 0 10px; }
  .stack-bar i { flex-basis: 0; border-radius: 3px; }
  .steps { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
  .steps li { display: grid; grid-template-columns: 22px 1fr; gap: 8px; line-height: 1.45; }
  .mark { width: 20px; height: 20px; border-radius: 50%; display: grid; place-items: center; font-size: 12px; background: var(--track); color: var(--text-2); font-weight: 700; }
  .done .mark { background: color-mix(in srgb, var(--good) 18%, transparent); color: var(--good); }
  .todo .mark { background: color-mix(in srgb, var(--bad) 16%, transparent); color: var(--bad); }
  :global(.steps .sub), :global(.list .sub) { display: block; font-size: 13px; color: var(--text-2); margin: 2px 0 0; }
  .proj { margin-top: 16px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; }
  .tile { display: grid; gap: 2px; padding: 12px 14px; border-radius: 10px; background: var(--track); }
  .gl { font-size: 12.5px; color: var(--text-2); }
  .tile b { font-size: 21px; }
  .disc { margin-top: 12px; }
</style>
