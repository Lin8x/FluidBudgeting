<script lang="ts">
  import { call } from "../lib/core";
  import { money, day, monthName } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast, type View } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import LineChart from "../components/LineChart.svelte";
  import Columns from "../components/Columns.svelte";
  import BarList from "../components/BarList.svelte";
  import Icon from "../components/Icon.svelte";
  import Delta from "../components/Delta.svelte";

  let d = $state<any>(null);
  $effect(() => {
    ui.rev;
    call("dashboard").then((r) => (d = r));
  });
  const history = $derived(d ? d.history.map((h: any) => ({ x: h.id, y: h.assets + h.liabilities })) : []);
  const scoreTone = $derived(!d?.score ? "" : d.score >= 75 ? "good" : d.score >= 50 ? "warn" : "bad");
  const verdictTone: Record<string, string> = { comfortable: "good", okay: "good", tight: "warn", short: "bad" };
  const statusTone: Record<string, string> = { met: "good", done: "good", on_track: "good", close: "warn", warn: "warn", behind: "bad", over: "bad", short: "bad" };
  const pct1 = (x: number | null | undefined) => (x == null ? "–" : `${x.toFixed(x < 10 && x > -10 ? 1 : 0)}%`);
  const movers = $derived(d?.compare ? [...d.compare.month.categories].filter((c: any) => c.change.diff !== 0).sort((a: any, b: any) => Math.abs(b.change.diff) - Math.abs(a.change.diff)).slice(0, 6) : []);
  const tips = $derived(d?.tips ? d.tips.slice(0, 5) : []);

  function go(action: string) {
    if (action === "profile") {
      ui.settingsSection = "profile";
      ui.view = "settings";
    } else if (action === "settings") {
      ui.settingsSection = "features";
      ui.view = "settings";
    } else ui.view = action as View;
  }
  async function dismiss(id: string) {
    await call("dismiss_tip", { id });
    toast(t("dash.tipHidden"));
    refresh();
  }
</script>

<header class="vh"><h1>{d?.profile?.job_title ? t("dash.titleFor", { job: d.profile.job_title }) : t("nav.overview")}</h1>
  {#if ui.lastAuto}<span class="faint">{t("updatedAgo", { when: new Date(ui.lastAuto).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }) })}</span>{/if}
  <span class="spacer"></span>
  <button class="btn" onclick={() => go("profile")}><Icon name="user" />{t("dash.profile")}</button>
</header>

{#if d}
  <div class="grid cols-3">
    {#if d.score != null}
      <section class="card" aria-labelledby="sc">
        <header><h3 id="sc">{t("dash.score")}</h3><span class="chip {scoreTone}">{t(d.score >= 75 ? "dash.scoreGood" : d.score >= 50 ? "dash.scoreOk" : "dash.scoreLow")}</span></header>
        <div class="score"><span class="hero num {scoreTone}">{d.score}</span><span class="faint">/ 100</span></div>
        <div class="bar"><i style:width="{d.score}%"></i></div>
        {#if d.standards}
          <ul class="list compact">
            {#each d.standards.slice(0, 4) as s}
              <li><span class="dot {statusTone[s.status] ?? ''}"></span><span class="grow title">{s.name}</span><span class="faint num">{Math.round(s.progress)}%</span></li>
            {/each}
          </ul>
        {/if}
      </section>
    {/if}

    {#if d.features.net_worth}
    <section class="card {d.score != null ? 'span2' : 'span3'}" aria-labelledby="nw">
      <header><h3 id="nw">{t("netWorth")}</h3>
        {#if d.real_change}<span class="chip {d.real_change.real >= 0 ? 'good' : 'bad'}" title={t("dash.realHelp")}>{money(d.real_change.real, { sign: true, compact: true })} {t("dash.afterInflation", { since: day(d.real_change.since) })}</span>{/if}
      </header>
      <div class="hero num" data-nw>{money(d.net_worth.net, { cents: false })}</div>
      <div class="row wrap kpis">
        <div class="kpi"><span class="label">{t("assets")}</span><span class="value num">{money(d.net_worth.assets, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("debts")}</span><span class="value num">{money(d.net_worth.liabilities, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("investments")}</span><span class="value num">{money(d.net_worth.investments, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("dash.liquid")}</span><span class="value num">{money(d.liquid, { compact: true })}</span></div>
      </div>
      <LineChart points={history} label={t("chart.netWorth")} xfmt={(x) => day(x)} height={130} />
    </section>
    {/if}

    {#if d.suggestions?.length}
      <section class="card span2" aria-labelledby="sg">
        <header><h3 id="sg"><Icon name="sparkle" /> {t("dash.suggestions")}</h3></header>
        <ul class="list">
          {#each d.suggestions.slice(0, 6) as s (s.id)}
            <li class="top">
              <span class="ic p{s.priority}"><Icon name={s.icon} /></span>
              <span class="grow"><div class="title wrap">{s.title}</div><div class="sub">{s.detail}</div></span>
              <span class="side">
                {#if s.impact > 0}<span class="chip good">{t("dash.perYear", { amount: money(s.impact, { compact: true, cents: false }) })}</span>{/if}
                {#if s.action}<button class="btn plain" onclick={() => go(s.action)}>{t("dash.open")}</button>{/if}
              </span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    <section class="card" aria-labelledby="mo">
      <header><h3 id="mo">{t("thisMonth")}</h3><span class="faint">{monthName(d.today.slice(0, 7))}</span></header>
      <div class="hero num">{money(d.month.spent, { cents: false })}</div>
      {#if d.compare}
        <div class="vs"><span class="faint">{t("dash.vsLastMonth")}</span><Delta change={d.compare.month.spent} goodWhenDown /></div>
        <div class="vs"><span class="faint">{t("dash.vsLastYear")}</span>{#if d.compare.month_yoy.complete}<Delta change={d.compare.month_yoy.spent} goodWhenDown />{:else}<span class="faint">{t("dash.noData")}</span>{/if}</div>
      {/if}
      <div class="row kpis">
        <div class="kpi"><span class="label">{t("income")}</span><span class="value num good">{money(d.month.income, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("left")}</span><span class="value num">{money(d.month.net, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("dash.projected")}</span><span class="value num">{money(d.stats.projected_month, { compact: true })}</span></div>
      </div>
      {#if d.month.random_count}
        <p class="faint small"><Icon name="dice" size={12} /> {d.month.random_included ? t("dash.randomIn", { n: d.month.random_count, amount: money(d.month.random, { compact: true }) }) : t("dash.randomOut", { n: d.month.random_count, amount: money(d.month.random, { compact: true }) })}</p>
      {/if}
      {#if d.insights?.length}
        <ul class="list insights">
          {#each d.insights as i}
            <li><Icon name={i.kind === "subs" ? "repeat" : "warn"} /><span class="grow">{i.text}</span><strong class="num">{money(i.amount, { compact: true })}</strong></li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="card" aria-labelledby="fl">
      <header><h3 id="fl">{t("dash.flow")}</h3><span class="faint">{t("dash.avgMonths", { n: d.flow.months })}</span></header>
      <div class="row kpis">
        <div class="kpi"><span class="label">{t("income")}</span><span class="value num">{money(d.flow.income, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("dash.spent")}</span><span class="value num">{money(d.flow.spent, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("dash.saved")}</span><span class="value num {d.flow.saved < 0 ? 'bad' : 'good'}">{money(d.flow.saved, { compact: true })}</span></div>
      </div>
      {#if d.flow.income > 0}
        {@const n = (d.flow.needs / d.flow.income) * 100}
        {@const w = (d.flow.wants / d.flow.income) * 100}
        {@const s = Math.max(0, 100 - n - w)}
        <div class="split" role="img" aria-label={t("dash.splitLabel", { needs: Math.round(n), wants: Math.round(w), saved: Math.round(s) })}>
          <i class="needs" style:width="{Math.min(100, n)}%"></i><i class="wants" style:width="{Math.min(100 - Math.min(100, n), w)}%"></i><i class="save" style:width="{s}%"></i>
        </div>
        <div class="legend small">
          <span><b class="sw needs"></b>{t("dash.needs")} {Math.round(n)}% <span class="faint">/ 50</span></span>
          <span><b class="sw wants"></b>{t("dash.wants")} {Math.round(w)}% <span class="faint">/ 30</span></span>
          <span><b class="sw save"></b>{t("dash.savings")} {Math.round(s)}% <span class="faint">/ 20</span></span>
        </div>
      {/if}
      <p class="faint small">{t("dash.savingsRate", { rate: pct1(d.flow.savings_rate) })}</p>
    </section>

    {#if d.income.gross_yearly > 0 && d.income.take_home}
      {@const th = d.income.take_home}
      <section class="card" aria-labelledby="tx">
        <header><h3 id="tx">{t("dash.incomeTaxes")}</h3><span class="chip">{t("dash.source." + d.income.source)}</span></header>
        <div class="hero num">{money(th.monthly, { cents: false })}<span class="faint unit">{t("dash.perMonthNet")}</span></div>
        <ul class="list compact">
          <li><span class="grow">{t("dash.gross")}</span><span class="num">{money(th.gross, { compact: true })}</span></li>
          <li><span class="grow">{t("dash.federal")}</span><span class="num">−{money(th.federal, { compact: true })}</span></li>
          <li><span class="grow">{t("dash.fica")}</span><span class="num">−{money(th.fica, { compact: true })}</span></li>
          <li><span class="grow">{t("dash.stateTax")}</span><span class="num">{th.state ? "−" + money(th.state, { compact: true }) : t("dash.none")}</span></li>
          <li><span class="grow"><strong>{t("dash.net")}</strong></span><strong class="num">{money(th.net, { compact: true })}</strong></li>
        </ul>
        <p class="faint small">{t("dash.effective", { rate: pct1(th.effective_rate) })}</p>
      </section>
    {/if}

    {#if d.survivability || d.salary}
      <section class="card" aria-labelledby="sv">
        <header><h3 id="sv">{t("dash.salaryCheck")}</h3><button class="btn plain" onclick={() => go("economy")}>{t("dash.details")}</button></header>
        {#if d.survivability}
          {@const sv = d.survivability}
          <p><span class="chip {verdictTone[sv.verdict]}">{t("verdict." + sv.verdict)}</span></p>
          <ul class="list compact">
            <li><span class="grow">{t("dash.avgCosts")}</span><span class="num">{money(sv.average, { compact: true })}{t("dash.mo")}</span></li>
            <li><span class="grow">{t("dash.highCosts")}</span><span class="num">{money(sv.high, { compact: true })}{t("dash.mo")}</span></li>
            <li><span class="grow">{t("dash.leftAvg")}</span><span class="num {sv.left_average < 0 ? 'bad' : 'good'}">{money(sv.left_average, { compact: true, sign: true })}</span></li>
            <li><span class="grow">{t("dash.neededGross")}</span><span class="num">{money(sv.needed_gross, { compact: true })}</span></li>
          </ul>
        {/if}
        {#if d.salary?.occupation}
          <p class="small">{t("dash.salaryVs", { job: d.salary.occupation, median: money(d.salary.local_median, { compact: true }), low: money(d.salary.low, { compact: true }), high: money(d.salary.high, { compact: true }) })}</p>
        {:else if !d.profile.job_title}
          <p class="small muted">{t("dash.addJob")} <button class="btn plain" onclick={() => go("profile")}>{t("dash.profile")}</button></p>
        {/if}
      </section>
    {/if}

    {#if d.debts && d.debts.debts.length}
      {@const db = d.debts}
      <section class="card" aria-labelledby="db">
        <header><h3 id="db"><Icon name="card" /> {t("dash.debts")}</h3><button class="btn plain" onclick={() => go("accounts")}>{t("manage")}</button></header>
        <div class="hero num bad">{money(db.total, { cents: false })}</div>
        <div class="row wrap kpis">
          <div class="kpi"><span class="label">{t("dash.interestMo")}</span><span class="value num">{money(db.monthly_interest, { compact: true })}</span></div>
          {#if db.utilization != null}<div class="kpi"><span class="label">{t("dash.utilization")}</span><span class="value num {db.utilization > 30 ? 'bad' : ''}">{pct1(db.utilization)}</span></div>{/if}
          {#if db.payoff_months}<div class="kpi"><span class="label">{t("dash.debtFree")}</span><span class="value num">{t("dash.months", { n: db.payoff_months })}</span></div>{/if}
        </div>
        <ul class="list compact">
          {#each db.debts.slice(0, 5) as x}
            <li><span class="grow"><div class="title">{x.name}</div><div class="sub">{t("dash.aprMin", { apr: x.apr, min: money(x.min_payment, { compact: true }) })}{#if x.utilization != null} · {pct1(x.utilization)} {t("dash.used")}{/if}</div></span><span class="num">{money(x.balance, { compact: true })}</span></li>
          {/each}
        </ul>
        {#if db.payoff_months}<p class="faint small">{t("dash.payoffPlan", { extra: money(db.extra, { compact: true }), interest: money(db.payoff_interest, { compact: true }) })}</p>{/if}
      </section>
    {/if}

    {#if d.goals}
      <section class="card" aria-labelledby="gl">
        <header><h3 id="gl"><Icon name="flag" /> {t("nav.goals")}</h3><button class="btn plain" onclick={() => go("goals")}>{d.goals.length ? t("manage") : t("goals.add")}</button></header>
        {#if d.goals.length}
          <ul class="list">
            {#each d.goals.filter((g: any) => !g.archived).slice(0, 5) as g (g.id)}
              <li><span class="grow">
                <span class="row"><span class="title">{g.name}</span><span class="spacer"></span><span class="chip {statusTone[g.status] ?? ''}">{t("goals.status." + g.status)}</span></span>
                <span class="bar"><i style:width="{Math.min(100, g.progress)}%" style:background={g.status === "over" || g.status === "behind" ? "var(--bad)" : undefined}></i></span>
                <span class="sub">{g.detail}</span>
              </span></li>
            {/each}
          </ul>
        {:else}<p class="empty">{t("goals.none")}</p>{/if}
      </section>
    {/if}

    {#if d.standards}
      <section class="card span2" aria-labelledby="st">
        <header><h3 id="st"><Icon name="target" /> {t("dash.standards")}</h3><button class="btn plain" onclick={() => go("settings")}>{t("dash.adjust")}</button></header>
        <ul class="list">
          {#each d.standards as s (s.id)}
            <li><span class="grow">
              <span class="row"><span class="title">{s.name}</span><span class="spacer"></span><span class="chip {statusTone[s.status] ?? ''}">{t("std." + s.status)}</span></span>
              <span class="bar"><i style:width="{Math.min(100, s.progress)}%" style:background={s.status === "behind" ? "var(--bad)" : s.status === "close" ? "var(--warn)" : undefined}></i></span>
              <span class="sub">{s.rule} · {s.detail}</span>
            </span></li>
          {/each}
        </ul>
      </section>
    {/if}

    <section class="card" aria-labelledby="ss">
      <header><h3 id="ss"><Icon name="chart" /> {t("dash.stats")}</h3></header>
      <dl class="stats">
        <div><dt>{t("stats.avgIncome")}</dt><dd class="num">{money(d.stats.avg_monthly_income, { compact: true })}</dd></div>
        <div><dt>{t("stats.avgSpending")}</dt><dd class="num">{money(d.stats.avg_monthly_spending, { compact: true })}</dd></div>
        <div><dt>{t("stats.savingsRate")}</dt><dd class="num">{pct1(d.stats.savings_rate)}</dd></div>
        <div><dt>{t("stats.daily")}</dt><dd class="num">{money(d.stats.daily_spend)}</dd></div>
        <div><dt>{t("stats.runway")}</dt><dd class="num">{d.stats.runway_months == null ? "–" : t("dash.months", { n: d.stats.runway_months })}</dd></div>
        <div><dt>{t("stats.fixed")}</dt><dd class="num">{pct1(d.stats.fixed_share)}</dd></div>
        <div><dt>{t("stats.stability")}</dt><dd class="num">{pct1(d.stats.income_stability)}</dd></div>
        <div><dt>{t("stats.dta")}</dt><dd class="num">{pct1(d.stats.debt_to_assets)}</dd></div>
        <div><dt>{t("stats.fi")}</dt><dd class="num">{money(d.stats.fi_number, { compact: true })} <span class="faint">({pct1(d.stats.fi_progress)})</span></dd></div>
        {#if d.stats.best_month}<div><dt>{t("stats.best")}</dt><dd class="num">{monthName(d.stats.best_month.month)} {money(d.stats.best_month.saved, { compact: true, sign: true })}</dd></div>{/if}
        {#if d.stats.worst_month}<div><dt>{t("stats.worst")}</dt><dd class="num">{monthName(d.stats.worst_month.month)} {money(d.stats.worst_month.saved, { compact: true, sign: true })}</dd></div>{/if}
      </dl>
    </section>

    {#if d.compare && movers.length}
      <section class="card" aria-labelledby="cm">
        <header><h3 id="cm"><Icon name="compare" /> {t("dash.movers")}</h3><button class="btn plain" onclick={() => go("goals")}>{t("dash.compareMore")}</button></header>
        <p class="faint small">{d.compare.month.label}</p>
        <ul class="list compact">
          {#each movers as c}
            <li><span class="dot" style:background={c.color}></span><span class="grow title">{c.name}</span><span class="faint num">{money(c.change.now, { compact: true })}</span><Delta change={c.change} goodWhenDown /></li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if tips.length}
      <section class="card span2" aria-labelledby="tp">
        <header><h3 id="tp"><Icon name="info" /> {t("dash.tips")}</h3><span class="faint small">{t("dash.tipsFor", { place: d.inflation?.name ?? d.profile.state ?? "" })}</span></header>
        <ul class="list">
          {#each tips as tp (tp.id)}
            <li class="top">
              <span class="grow"><div class="title wrap">{tp.title} <span class="chip">{t("tipkind." + tp.kind)}</span></div><div class="sub">{tp.detail}</div></span>
              <span class="side">
                {#if tp.saves > 0}<span class="chip good">{t("dash.upTo", { amount: money(tp.saves, { compact: true, cents: false }) })}</span>{/if}
                {#if tp.url}<button class="btn plain" onclick={() => openExternal(tp.url)}><Icon name="open" />{t("dash.learn")}</button>{/if}
                <button class="icon-btn" title={t("dash.hideTip")} aria-label={t("dash.hideTip")} onclick={() => dismiss(tp.id)}><Icon name="close" /></button>
              </span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if d.inflation}
      <section class="card" aria-labelledby="in">
        <header><h3 id="in"><Icon name="globe" /> {t("dash.inflation")}</h3><button class="btn plain" onclick={() => go("economy")}>{t("dash.details")}</button></header>
        <p class="faint small">{d.inflation.name} · {t("dash.yearOver", { month: d.inflation.month })}</p>
        <dl class="stats">
          <div><dt>{t("infl.all")}</dt><dd class="num">{pct1(d.inflation.all)}</dd></div>
          <div><dt>{t("infl.food")}</dt><dd class="num">{pct1(d.inflation.food)}</dd></div>
          <div><dt>{t("infl.shelter")}</dt><dd class="num">{pct1(d.inflation.shelter)}</dd></div>
          <div><dt>{t("infl.energy")}</dt><dd class="num">{pct1(d.inflation.energy)}</dd></div>
        </dl>
        {#if d.benefits_count}<button class="btn" onclick={() => go("economy")}><Icon name="gift" />{t("dash.benefits", { n: d.benefits_count })}</button>{/if}
      </section>
    {/if}

    {#if d.upcoming}
      <section class="card" aria-labelledby="rec">
        <header><h3 id="rec">{t("upcoming")}</h3><span class="faint num">{money(d.upcoming.reduce((s: number, r: any) => s + r.amount, 0), { compact: true })}</span></header>
        {#if d.upcoming.length}
          <ul class="list compact">
            {#each d.upcoming.slice(0, 7) as r}
              <li><Icon name="calendar" /><span class="grow"><div class="title">{r.name}</div><div class="sub">{day(r.next)} · {t("every", { n: r.every_days })}</div></span><span class="num">{money(r.amount)}</span></li>
            {/each}
          </ul>
        {:else}<p class="empty">{t("noRecurring")}</p>{/if}
      </section>
    {/if}

    <section class="card" aria-labelledby="bud">
      <header><h3 id="bud">{t("nav.budgets")}</h3><button class="btn plain" onclick={() => go("budgets")}>{t("manage")}</button></header>
      {#if d.budgets.length}
        <ul class="list">
          {#each d.budgets.slice(0, 6) as b}
            <li><span class="grow">
              <span class="row"><span class="title">{b.name}</span><span class="spacer"></span><span class="num {b.over ? 'bad' : ''}">{money(b.spent, { compact: true })} / {money(b.limit + b.carried, { compact: true })}</span></span>
              <span class="bar"><i style:width="{Math.min(100, (b.spent / Math.max(1, b.limit + b.carried)) * 100)}%" style:background={b.over ? "var(--bad)" : undefined}></i></span>
            </span></li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("noBudgets")} <button class="btn plain" onclick={() => go("budgets")}>{t("addBudget")}</button></p>{/if}
    </section>

    <section class="card" aria-labelledby="cat">
      <header><h3 id="cat">{t("topCategories")}</h3></header>
      {#if d.month.by_category.length}
        <BarList items={d.month.by_category.slice(0, 6)} total={d.month.spent} onpick={() => go("spending")} />
      {:else}<p class="empty">{t("noSpending")}</p>{/if}
    </section>

    <section class="card span2" aria-labelledby="trend">
      <header><h3 id="trend">{t("chart.monthly")}</h3></header>
      <Columns data={d.monthly} />
    </section>

    <section class="card" aria-labelledby="big">
      <header><h3 id="big">{t("biggestPayments")}</h3><button class="btn plain" onclick={() => go("spending")}>{t("seeAll")}</button></header>
      {#if d.month.biggest.length}
        <ul class="list compact">
          {#each d.month.biggest.slice(0, 6) as b}
            <li><span class="grow"><div class="title">{b.vendor_name || b.payee}</div><div class="sub">{day(b.date)}</div></span><strong class="num">{money(b.amount)}</strong></li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("noSpending")}</p>{/if}
    </section>
  </div>
  {#if d.conflicts}
    <p class="banner-c row"><Icon name="warn" /> {t("conflicts", { n: d.conflicts })} <button class="btn plain" onclick={() => go("settings")}>{t("review")}</button></p>
  {/if}
{/if}

<style>
  .span2 { grid-column: span 2; }
  .span3 { grid-column: 1 / -1; }
  @media (max-width: 760px) { .span2 { grid-column: auto; } }
  .kpis { gap: 22px; margin: 10px 0; }
  .insights { margin-top: 8px; }
  .insights :global(svg) { color: var(--warn); }
  p { margin: 4px 0; }
  .small { font-size: 11.5px; }
  .banner-c { margin-top: 14px; color: var(--warn); }
  .score { display: flex; align-items: baseline; gap: 6px; margin-bottom: 8px; }
  .compact > li { min-height: 32px; padding: 6px 2px; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--text-3); flex: none; }
  .dot.good { background: var(--good); } .dot.warn { background: var(--warn); } .dot.bad { background: var(--bad); }
  li.top { align-items: flex-start; }
  .title.wrap { white-space: normal; font-weight: 600; }
  .side { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; flex: none; }
  .ic { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 8px; background: var(--accent-soft); color: var(--accent); flex: none; }
  .ic.p1 { background: color-mix(in srgb, var(--bad) 14%, transparent); color: var(--bad); }
  .vs { display: flex; justify-content: space-between; align-items: center; gap: 8px; font-size: 12px; margin: 2px 0; }
  .split { display: flex; height: 10px; border-radius: 5px; overflow: hidden; background: var(--track); gap: 2px; margin: 8px 0 6px; }
  .split i { display: block; height: 100%; }
  .needs { background: var(--series-1); } .wants { background: var(--series-2, var(--warn)); } .save { background: var(--good); }
  .legend { display: flex; flex-wrap: wrap; gap: 12px; color: var(--text-2); }
  .sw { display: inline-block; width: 8px; height: 8px; border-radius: 2px; margin-right: 5px; }
  .unit { font-size: 13px; font-weight: 500; margin-left: 6px; }
  .stats { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px 16px; margin: 6px 0 10px; }
  .stats dt { font-size: 11.5px; color: var(--text-2); }
  .stats dd { margin: 0; font-weight: 650; }
</style>
