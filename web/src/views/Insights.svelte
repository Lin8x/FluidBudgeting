<script lang="ts">
  import { toneColor, toneWeight } from "../lib/tone";
  // The full analysis behind the home page, grouped by question.
  import { call } from "../lib/core";
  import { money, monthName } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast, type View } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import Columns from "../components/Columns.svelte";
  import Icon from "../components/Icon.svelte";
  import Expand from "../components/Expand.svelte";

  let d = $state<any>(null);
  $effect(() => {
    ui.rev;
    call("dashboard").then((r) => (d = r));
  });
  const tone: Record<string, string> = { met: "good", done: "good", on_track: "good", comfortable: "good", okay: "good", close: "warn", warn: "warn", tight: "warn", behind: "bad", over: "bad", short: "bad" };
  const pct1 = (x: number | null | undefined) => (x == null ? "–" : `${x.toFixed(Math.abs(x) < 10 ? 1 : 0)}%`);

  function go(action: string) {
    if (action === "profile" || action === "settings") {
      ui.settingsSection = action === "profile" ? "profile" : "features";
      ui.view = "settings";
    } else ui.view = action as View;
  }
  async function dismiss(id: string) {
    await call("dismiss_tip", { id });
    toast(t("dash.tipHidden"));
    refresh();
  }
</script>

<header class="vh"><h1>{t("nav.insights")}</h1>
  <button class="btn" onclick={() => go("profile")}><Icon name="user" />{t("dash.profile")}</button>
</header>

{#if d}
  {#if d.score != null || d.standards}
    <h2 class="group">{t("ins.health")}</h2>
    <div class="grid cols-3">
      {#if d.score != null}
        <section class="card center">
          <div class="ring" style:--p={d.score} class:good={d.score >= 75} class:warn={d.score >= 50 && d.score < 75} class:bad={d.score < 50}>
            <span class="num">{d.score}</span>
          </div>
          <p class="big-label">{t(d.score >= 75 ? "dash.scoreGood" : d.score >= 50 ? "dash.scoreOk" : "dash.scoreLow")}</p>
          <p class="faint small">{t("ins.scoreHelp")}</p>
        </section>
      {/if}
      {#if d.standards}
        <section class="card {d.score != null ? 'span2' : 'span3'}">
          <ul class="list">
            {#each d.standards as s (s.id)}
              <li><span class="grow">
                <span class="row"><span class="title strong">{s.name}</span><span class="spacer"></span><span class="status" style:color={toneColor(s.progress - 60, 40)}>{t("std." + s.status)}</span></span>
                <span class="bar thin"><i style:width="{Math.min(100, s.progress)}%" style:background={toneColor(s.progress - 60, 40)}></i></span>
                <span class="sub"><b>{s.rule}.</b> {s.detail}</span>
              </span></li>
            {/each}
          </ul>
        </section>
      {/if}
    </div>
  {/if}

  {#if d.suggestions?.length}
    <h2 class="group">{t("ins.next")}</h2>
    <section class="card">
      <ul class="list">
        {#each d.suggestions as s (s.id)}
          <li class="top">
            <span class="pri p{s.priority}" aria-hidden="true"></span>
            <span class="grow"><div class="strong">{s.title}</div><div class="sub">{s.detail}</div></span>
            {#if s.impact > 0}<span class="num small nowrap" style:color={toneColor(s.impact, 300000)} style:font-weight={toneWeight(s.impact, 300000)}>{t("dash.perYear", { amount: money(s.impact, { compact: true, cents: false }) })}</span>{/if}
            {#if s.action}<button class="btn" onclick={() => go(s.action)}>{t("dash.open")}</button>{/if}
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  <h2 class="group">{t("ins.income")}</h2>
  <div class="grid cols-3">
    <section class="card">
      <h3>{t("dash.flow")}</h3>
      <p class="faint small">{t("dash.avgMonths", { n: d.flow.months })}</p>
      <dl class="pairs">
        <div><dt>{t("income")}</dt><dd class="num">{money(d.flow.income, { compact: true })}</dd></div>
        <div><dt>{t("dash.spent")}</dt><dd class="num">{money(d.flow.spent, { compact: true })}</dd></div>
        <div><dt>{t("dash.saved")}</dt><dd class="num" style:color={toneColor(d.flow.income ? (d.flow.saved / d.flow.income) * 100 : d.flow.saved, 25)} style:font-weight={700}>{money(d.flow.saved, { compact: true })}</dd></div>
      </dl>
      {#if d.flow.income > 0}
        {@const n = (d.flow.needs / d.flow.income) * 100}
        {@const w = (d.flow.wants / d.flow.income) * 100}
        {@const s = Math.max(0, 100 - n - w)}
        <div class="split" role="img" aria-label={t("dash.splitLabel", { needs: Math.round(n), wants: Math.round(w), saved: Math.round(s) })}>
          <i class="needs" style:width="{Math.min(100, n)}%"></i><i class="wants" style:width="{Math.min(100 - Math.min(100, n), w)}%"></i><i class="save" style:width="{s}%"></i>
        </div>
        <div class="legend small">
          <span><b class="sw needs"></b>{t("dash.needs")} {Math.round(n)}%</span>
          <span><b class="sw wants"></b>{t("dash.wants")} {Math.round(w)}%</span>
          <span><b class="sw save"></b>{t("dash.savings")} {Math.round(s)}%</span>
        </div>
        <p class="faint small">{t("ins.goal503020")}</p>
      {/if}
    </section>

    {#if d.income.gross_yearly > 0 && d.income.take_home}
      {@const th = d.income.take_home}
      <section class="card">
        <h3>{t("dash.incomeTaxes")}</h3>
        <p class="faint small">{t("dash.source." + d.income.source)}</p>
        <div class="figure num">{money(th.monthly, { cents: false })}<span class="unit">{t("dash.perMonthNet")}</span></div>
        <dl class="pairs">
          <div><dt>{t("dash.gross")}</dt><dd class="num">{money(th.gross, { compact: true })}</dd></div>
          <div><dt>{t("ins.taxes")}</dt><dd class="num">{money(th.federal + th.fica + th.state, { compact: true })}</dd></div>
          <div><dt>{t("ins.rate")}</dt><dd class="num">{pct1(th.effective_rate)}</dd></div>
        </dl>
      </section>
    {/if}

    {#if d.survivability || d.salary}
      <section class="card">
        <h3>{t("dash.salaryCheck")}</h3>
        {#if d.survivability}
          {@const sv = d.survivability}
          <p class="verdict {tone[sv.verdict]}">{t("verdict." + sv.verdict)}</p>
          <dl class="pairs">
            <div><dt>{t("dash.avgCosts")}</dt><dd class="num">{money(sv.average, { compact: true })}{t("dash.mo")}</dd></div>
            <div><dt>{t("dash.leftAvg")}</dt><dd class="num" style:color={toneColor(sv.average ? (sv.left_average / sv.average) * 100 : sv.left_average, 60)} style:font-weight={700}>{money(sv.left_average, { compact: true, sign: true })}</dd></div>
            <div><dt>{t("dash.neededGross")}</dt><dd class="num">{money(sv.needed_gross, { compact: true })}</dd></div>
          </dl>
        {/if}
        {#if d.salary?.occupation}
          <p class="small muted">{t("dash.salaryVs", { job: d.salary.occupation, median: money(d.salary.local_median, { compact: true }), low: money(d.salary.low, { compact: true }), high: money(d.salary.high, { compact: true }) })}</p>
        {:else if !d.profile.job_title}
          <p class="small muted">{t("dash.addJob")}</p>
        {/if}
        <button class="btn plain" onclick={() => go("economy")}>{t("dash.details")}</button>
      </section>
    {/if}
  </div>

  {#if d.debts && d.debts.debts.length}
    {@const db = d.debts}
    <h2 class="group">{t("dash.debts")}</h2>
    <section class="card">
      <div class="tiles">
        <div><span class="label">{t("ins.owed")}</span><span class="figure num">{money(db.total, { cents: false })}</span></div>
        <div><span class="label">{t("dash.interestMo")}</span><span class="figure num" style:color={toneColor(-db.monthly_interest, 15000)}>{money(db.monthly_interest, { cents: false })}</span></div>
        {#if db.utilization != null}<div><span class="label">{t("dash.utilization")}</span><span class="figure num" style:color={toneColor(30 - db.utilization, 30)}>{pct1(db.utilization)}</span></div>{/if}
        {#if db.payoff_months}<div><span class="label">{t("dash.debtFree")}</span><span class="figure num">{t("dash.months", { n: db.payoff_months })}</span></div>{/if}
      </div>
      <ul class="list">
        {#each db.debts as x}
          <li><span class="grow"><div class="strong">{x.name}</div><div class="sub">{t("dash.aprMin", { apr: x.apr, min: money(x.min_payment, { compact: true }) })}{#if x.utilization != null}&nbsp;· {pct1(x.utilization)} {t("dash.used")}{/if}</div></span><span class="num">{money(x.balance)}</span></li>
        {/each}
      </ul>
      {#if db.payoff_months}<p class="faint small">{t("dash.payoffPlan", { extra: money(db.extra, { compact: true }), interest: money(db.payoff_interest, { compact: true }) })}</p>{/if}
    </section>
  {/if}

  <h2 class="group">{t("ins.trends")}</h2>
  <section class="card">
    <h3>{t("chart.monthly")}</h3>
    <p class="faint small">{t("ins.monthlyHelp")}</p>
    <Expand title={t("chart.monthly")}>
      {#snippet children(big)}<Columns data={d.monthly} height={big ? 380 : 190} />{/snippet}
    </Expand>
  </section>

  <section class="card tiles-card">
    <div class="tiles">
      <div><span class="label">{t("stats.savingsRate")}</span><span class="figure num" style:color={toneColor(d.stats.savings_rate - 10, 20)}>{pct1(d.stats.savings_rate)}</span><span class="hint">{t("hint.savingsRate")}</span></div>
      <div><span class="label">{t("stats.daily")}</span><span class="figure num">{money(d.stats.daily_spend, { cents: false })}</span><span class="hint">{t("hint.daily")}</span></div>
      <div><span class="label">{t("stats.runway")}</span><span class="figure num" style:color={d.stats.runway_months == null ? undefined : toneColor(d.stats.runway_months - 3, 3)}>{d.stats.runway_months == null ? "–" : t("dash.months", { n: d.stats.runway_months })}</span><span class="hint">{t("hint.runway")}</span></div>
      <div><span class="label">{t("stats.fixed")}</span><span class="figure num">{pct1(d.stats.fixed_share)}</span><span class="hint">{t("hint.fixed")}</span></div>
      <div><span class="label">{t("stats.stability")}</span><span class="figure num" style:color={toneColor(d.stats.income_stability - 70, 30)}>{pct1(d.stats.income_stability)}</span><span class="hint">{t("hint.stability")}</span></div>
      <div><span class="label">{t("stats.fi")}</span><span class="figure num">{pct1(d.stats.fi_progress)}</span><span class="hint">{t("hint.fi")}</span></div>
      {#if d.stats.best_month}<div><span class="label">{t("stats.best")}</span><span class="figure num">{monthName(d.stats.best_month.month)}</span><span class="hint">{t("hint.best")}</span></div>{/if}
      {#if d.stats.worst_month}<div><span class="label">{t("stats.worst")}</span><span class="figure num">{monthName(d.stats.worst_month.month)}</span><span class="hint">{t("hint.worst")}</span></div>{/if}
    </div>
  </section>

  {#if d.tips?.length}
    <h2 class="group">{t("dash.tips")}</h2>
    <section class="card">
      <ul class="list">
        {#each d.tips as tp (tp.id)}
          <li class="top">
            <span class="grow"><div class="strong">{tp.title}</div><div class="sub">{tp.detail}</div></span>
            {#if tp.saves > 0}<span class="num small nowrap" style:color={toneColor(tp.saves, 200000)} style:font-weight={toneWeight(tp.saves, 200000)}>{t("dash.upTo", { amount: money(tp.saves, { compact: true, cents: false }) })}</span>{/if}
            {#if tp.url}<button class="btn" onclick={() => openExternal(tp.url)}>{t("dash.learn")}</button>{/if}
            <button class="icon-btn" title={t("dash.hideTip")} aria-label={t("dash.hideTip")} onclick={() => dismiss(tp.id)}><Icon name="close" /></button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if d.inflation}
    <h2 class="group">{t("dash.inflation")}</h2>
    <section class="card">
      <div class="tiles">
        <div><span class="label">{t("infl.all")}</span><span class="figure num" style:color={toneColor(d.inflation.all - 2.5, 10, false)}>{pct1(d.inflation.all)}</span></div>
        <div><span class="label">{t("infl.food")}</span><span class="figure num" style:color={toneColor(d.inflation.food - 2.5, 10, false)}>{pct1(d.inflation.food)}</span></div>
        <div><span class="label">{t("infl.shelter")}</span><span class="figure num" style:color={toneColor(d.inflation.shelter - 2.5, 10, false)}>{pct1(d.inflation.shelter)}</span></div>
        <div><span class="label">{t("infl.energy")}</span><span class="figure num" style:color={toneColor(d.inflation.energy - 2.5, 10, false)}>{pct1(d.inflation.energy)}</span></div>
      </div>
      <div class="row wrap">
        <span class="faint small">{d.inflation.name} · {t("dash.yearOver", { month: d.inflation.month })}</span>
        <span class="spacer"></span>
        {#if d.benefits_count}<button class="btn" onclick={() => go("economy")}><Icon name="gift" />{t("dash.benefits", { n: d.benefits_count })}</button>{/if}
        <button class="btn plain" onclick={() => go("economy")}>{t("dash.details")}</button>
      </div>
    </section>
  {/if}
{/if}

<style>
  .span2 { grid-column: span 2; }
  .span3 { grid-column: 1 / -1; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .span2 { grid-column: auto; }
  .group { font-size: 17px; margin: 30px 0 12px; }
  .group:first-of-type { margin-top: 4px; }
  p { margin: 4px 0; }
  .small { font-size: 12px; }
  .nowrap { white-space: nowrap; }
  .strong { font-weight: 600; }
  li.top { align-items: flex-start; }
  li.top .grow .sub { margin-top: 2px; line-height: 1.45; }
  .center { display: grid; justify-items: center; text-align: center; align-content: center; gap: 6px; }
  .ring { --c: var(--accent); width: 112px; height: 112px; border-radius: 50%; display: grid; place-items: center; background: conic-gradient(var(--c) calc(var(--p) * 1%), var(--track) 0); }
  .ring.good { --c: var(--good); } .ring.warn { --c: var(--warn); } .ring.bad { --c: var(--bad); }
  .ring span { width: 90px; height: 90px; border-radius: 50%; background: var(--card); display: grid; place-items: center; font-size: 32px; font-weight: 700; }
  .big-label { font-size: 15px; font-weight: 600; }
  .status { font-size: 12px; font-weight: 600; color: var(--text-2); }
  .bar.thin { display: block; height: 5px; margin: 6px 0 4px; }
  .status { font-weight: 650; }
  .pri { width: 6px; height: 6px; border-radius: 50%; margin-top: 7px; flex: none; background: var(--text-3); }
  .pri.p1 { background: var(--bad); } .pri.p2 { background: var(--warn); }
  .pairs { display: grid; gap: 8px; margin: 12px 0; }
  .pairs > div { display: flex; justify-content: space-between; gap: 8px; }
  .pairs dt { color: var(--text-2); } .pairs dd { margin: 0; font-weight: 600; }
  .figure { display: block; font-size: 24px; font-weight: 650; letter-spacing: -0.01em; }
  .unit { font-size: 13px; font-weight: 500; color: var(--text-2); margin-left: 6px; }
  .verdict { font-size: 20px; font-weight: 650; margin: 8px 0 0; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 18px; margin-bottom: 12px; }
  .hint { display: block; font-size: 12px; color: var(--text-3); margin-top: 2px; line-height: 1.35; }
  .tiles .label { display: block; font-size: 12px; color: var(--text-2); margin-bottom: 2px; }
  .tiles-card { margin-top: 16px; }
  .tiles-card .tiles { margin: 0; }
  .split { display: flex; height: 8px; border-radius: 4px; overflow: hidden; background: var(--track); gap: 2px; margin: 8px 0 6px; }
  .split i { display: block; height: 100%; }
  .needs { background: var(--series-1); } .wants { background: var(--series-2); } .save { background: var(--good); }
  .legend { display: flex; flex-wrap: wrap; gap: 12px; color: var(--text-2); }
  .sw { display: inline-block; width: 8px; height: 8px; border-radius: 2px; margin-right: 5px; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex: none; }
  h3 { font-size: 14px; color: var(--text); }
</style>
