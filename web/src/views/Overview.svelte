<script lang="ts">
  // Home: everything that matters, readable at a glance. Detail lives one click away.
  import { call } from "../lib/core";
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, type View } from "../lib/state.svelte";
  import Icon from "../components/Icon.svelte";

  let d = $state<any>(null);
  $effect(() => {
    ui.rev;
    call("dashboard").then((r) => (d = r));
  });

  const glance = $derived.by(() => {
    if (!d) return null;
    const [y, m, dd] = d.today.split("-").map(Number);
    const days = new Date(y, m, 0).getDate();
    const monthEnd = `${d.today.slice(0, 8)}${String(days).padStart(2, "0")}`;
    const bills = (d.upcoming ?? []).filter((r: any) => r.next <= monthEnd);
    const billsDue = bills.reduce((s: number, r: any) => s + r.amount, 0);
    const income = Math.max(d.flow.income, d.month.income);
    const typical = d.stats.avg_monthly_spending || d.month.spent;
    const left = income - d.month.spent - billsDue;
    const projected = d.stats.projected_month;
    const status = income <= 0 ? "none" : left < 0 ? "over" : projected > typical * 1.1 ? "fast" : "ok";
    return { day: dd, days, billsDue, bills: bills.length, income, typical, left, status, spentShare: typical ? d.month.spent / typical : 0, dayShare: dd / days };
  });
  const attention = $derived(d ? d.budgets.filter((b: any) => b.over || b.spent > b.pace).slice(0, 4) : []);
  const goals = $derived(d?.goals ? d.goals.filter((g: any) => !g.archived).slice(0, 3) : []);
  const debt = $derived(d ? (d.debts?.total ?? -d.net_worth.liabilities) : 0);

  function go(v: string) {
    if (v === "profile" || v === "settings") {
      ui.settingsSection = v === "profile" ? "profile" : "features";
      ui.view = "settings";
    } else ui.view = v as View;
  }
</script>

<header class="vh"><h1>{t("home.title")}</h1>
  {#if ui.lastAuto}<span class="faint">{t("updatedAgo", { when: new Date(ui.lastAuto).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }) })}</span>{/if}
  <button class="icon-btn gear" aria-label={t("nav.settings")} onclick={() => (ui.view = "settings")}><Icon name="settings" size={20} /></button>
</header>

{#if d && glance}
  <section class="card hero-card">
    <div class="hero-main">
      <p class="status {glance.status}">
        <Icon name={glance.status === "ok" ? "check" : glance.status === "none" ? "info" : "warn"} size={16} />
        {t("home.status." + glance.status)}
      </p>
      {#if glance.status === "none"}
        <span class="label">{t("home.spentSoFar")}</span>
        <div class="big num">{money(d.month.spent, { cents: false })}</div>
      {:else}
        <span class="label">{t("home.leftToSpend")}</span>
        <div class="big num" class:bad={glance.left < 0}>{money(glance.left, { cents: false })}</div>
        <p class="muted">{glance.billsDue ? t("home.afterBills", { amount: money(glance.billsDue, { cents: false }), n: glance.bills }) : t("home.noBills")}</p>
      {/if}
    </div>
    <div class="pace">
      <div class="row"><span class="label">{t("home.spentOf", { spent: money(d.month.spent, { cents: false }), typical: money(glance.typical, { cents: false }) })}</span><span class="spacer"></span><span class="faint small">{t("home.dayOf", { day: glance.day, days: glance.days })}</span></div>
      <div class="track" role="img" aria-label={t("home.paceLabel", { spent: Math.round(glance.spentShare * 100), day: Math.round(glance.dayShare * 100) })}>
        <i class:over={glance.spentShare > glance.dayShare + 0.1} style:width="{Math.min(100, glance.spentShare * 100)}%"></i>
        <b style:left="{glance.dayShare * 100}%"></b>
      </div>
      <p class="faint small">{t("home.paceHelp")}</p>
    </div>
  </section>

  <div class="tiles">
    {#if d.features.net_worth}
      <button class="card tile" onclick={() => go("accounts")}>
        <span class="label">{t("netWorth")}</span>
        <span class="value num" data-nw>{money(d.net_worth.net, { cents: false, compact: Math.abs(d.net_worth.net) >= 1e8 })}</span>
        {#if d.real_change}<span class="sub {d.real_change.nominal >= 0 ? 'good' : 'bad'}">{money(d.real_change.nominal, { sign: true, compact: true })} {t("home.thisYear")}</span>{/if}
      </button>
    {/if}
    <button class="card tile" onclick={() => go("accounts")}>
      <span class="label">{t("dash.liquid")}</span>
      <span class="value num">{money(d.liquid, { cents: false })}</span>
      {#if d.stats.runway_months != null}<span class="sub faint">{t("home.runway", { n: d.stats.runway_months })}</span>{/if}
    </button>
    <button class="card tile" onclick={() => go(d.debts ? "insights" : "accounts")}>
      <span class="label">{t("debts")}</span>
      <span class="value num">{money(debt, { cents: false })}</span>
      {#if d.debts?.monthly_interest}<span class="sub bad">{t("home.interest", { amount: money(d.debts.monthly_interest, { cents: false }) })}</span>{:else}<span class="sub faint">{t("home.noInterest")}</span>{/if}
    </button>
    {#if d.score != null}
      <button class="card tile" onclick={() => go("insights")}>
        <span class="label">{t("dash.score")}</span>
        <span class="value num">{d.score}<span class="of">/100</span></span>
        <span class="sub {d.score >= 75 ? 'good' : d.score >= 50 ? 'warn' : 'bad'}">{t(d.score >= 75 ? "dash.scoreGood" : d.score >= 50 ? "dash.scoreOk" : "dash.scoreLow")}</span>
      </button>
    {/if}
  </div>

  <div class="grid cols-2">
    {#if d.suggestions?.length}
      <section class="card">
        <header><h3>{t("ins.next")}</h3><button class="btn plain" onclick={() => go("insights")}>{t("home.seeAll")}</button></header>
        <ol class="steps">
          {#each d.suggestions.filter((s: any) => s.id !== "profile" || d.profile.state).slice(0, 3) as s (s.id)}
            <li>
              <button class="step" onclick={() => go(s.action || "insights")}>
                <span class="n" class:p1={s.priority === 1}></span>
                <span class="grow">{s.title}</span>
                {#if s.impact > 0}<span class="num good small">{t("dash.perYear", { amount: money(s.impact, { compact: true, cents: false }) })}</span>{/if}
                <Icon name="chevron" size={14} />
              </button>
            </li>
          {/each}
        </ol>
      </section>
    {/if}

    <section class="card">
      <header><h3>{t("home.where")}</h3><button class="btn plain" onclick={() => go("spending")}>{t("home.seeAll")}</button></header>
      {#if d.month.by_category.length}
        {@const top = d.month.by_category.slice(0, 5)}
        {@const max = Math.max(1, ...top.map((c: any) => c.amount))}
        <ul class="cats">
          {#each top as c (c.id)}
            <li>
              <span class="name">{c.name}</span>
              <span class="cbar"><i style:width="{(c.amount / max) * 100}%" style:background={c.color || "var(--series-1)"}></i></span>
              <span class="num amt">{money(c.amount, { cents: false })}</span>
            </li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("noSpending")}</p>{/if}
    </section>
  </div>

  <div class="grid cols-3 lower">
    {#if d.upcoming}
      <section class="card">
        <header><h3>{t("home.comingUp")}</h3></header>
        {#if d.upcoming.length}
          <ul class="list compact">
            {#each d.upcoming.slice(0, 4) as r}
              <li><span class="when">{day(r.next)}</span><span class="grow title">{r.name}</span><span class="num">{money(r.amount, { cents: false })}</span></li>
            {/each}
          </ul>
        {:else}<p class="quiet">{t("noRecurring")}</p>{/if}
      </section>
    {/if}

    <section class="card">
      <header><h3>{t("nav.budgets")}</h3><button class="btn plain" onclick={() => go("budgets")}>{t("manage")}</button></header>
      {#if !d.budgets.length}
        <p class="quiet">{t("noBudgets")}</p>
      {:else if attention.length}
        <ul class="list compact">
          {#each attention as b}
            <li><span class="grow title">{b.name}</span><span class="num {b.over ? 'bad' : 'warn'}">{b.over ? t("home.overBy", { amount: money(-b.remaining, { cents: false }) }) : t("home.aheadOfPace")}</span></li>
          {/each}
        </ul>
      {:else}
        <p class="quiet good"><Icon name="check" size={14} /> {t("home.budgetsOk", { n: d.budgets.length })}</p>
      {/if}
    </section>

    {#if d.goals}
      <section class="card">
        <header><h3>{t("nav.goals")}</h3><button class="btn plain" onclick={() => go("goals")}>{goals.length ? t("manage") : t("goals.add")}</button></header>
        {#if goals.length}
          <ul class="list compact">
            {#each goals as g (g.id)}
              <li><span class="grow"><span class="row"><span class="title">{g.name}</span><span class="spacer"></span><span class="faint small num">{Math.round(g.progress)}%</span></span>
                <span class="bar thin"><i style:width="{Math.min(100, g.progress)}%" style:background={g.status === "over" || g.status === "behind" ? "var(--bad)" : undefined}></i></span></span></li>
            {/each}
          </ul>
        {:else}<p class="quiet">{t("goals.none")}</p>{/if}
      </section>
    {/if}
  </div>

  {#if !d.profile.state}
    <button class="card nudge" onclick={() => go("profile")}><Icon name="user" /> <span class="grow">{t("home.profileNudge")}</span><Icon name="chevron" /></button>
  {/if}
  {#if d.conflicts}
    <p class="banner-c row"><Icon name="warn" /> {t("conflicts", { n: d.conflicts })} <button class="btn plain" onclick={() => go("settings")}>{t("review")}</button></p>
  {/if}
{/if}

<style>
  .small { font-size: 12px; }
  .label { font-size: 13px; color: var(--text-2); font-weight: 500; }
  .hero-card { display: grid; grid-template-columns: 1fr 1fr; gap: 32px; align-items: center; padding: 26px 28px; margin-bottom: 16px; }
  @media (max-width: 860px) { .hero-card { grid-template-columns: 1fr; gap: 20px; } }
  .hero-main p { margin: 4px 0 0; }
  .status { display: flex; align-items: center; gap: 6px; font-weight: 600; font-size: 14px; margin: 0 0 14px !important; }
  .status.ok { color: var(--good); } .status.fast { color: var(--warn); } .status.over { color: var(--bad); } .status.none { color: var(--text-2); }
  .big { font-size: 48px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.05; margin: 2px 0; }
  .pace p { margin: 8px 0 0; }
  .track { position: relative; height: 12px; border-radius: 6px; background: var(--track); margin-top: 10px; }
  .track i { position: absolute; inset: 0 auto 0 0; border-radius: 6px; background: var(--series-1); }
  .track i.over { background: var(--warn); }
  .track b { position: absolute; top: -4px; bottom: -4px; width: 2px; background: var(--text); border-radius: 1px; transform: translateX(-1px); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 16px; margin-bottom: 16px; }
  .tile { all: unset; box-sizing: border-box; display: grid; gap: 4px; background: var(--card); border: 0.5px solid var(--line); border-radius: var(--radius); box-shadow: var(--shadow); padding: 18px 20px; cursor: default; }
  .tile:hover { border-color: var(--line-strong); }
  .tile:focus-visible { outline: 2px solid var(--accent); }
  .tile .value { font-size: 26px; font-weight: 680; letter-spacing: -0.02em; }
  .tile .of { font-size: 14px; color: var(--text-3); font-weight: 500; margin-left: 2px; }
  .tile .sub { font-size: 12.5px; }
  .grid { gap: 16px; }
  .lower { margin-top: 16px; }
  .card > header { margin-bottom: 10px; }
  h3 { font-size: 14px; color: var(--text); }
  .steps { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  .step { all: unset; box-sizing: border-box; display: flex; align-items: center; gap: 12px; width: 100%; padding: 10px 8px; border-radius: 8px; cursor: default; font-weight: 520; }
  .step:hover { background: var(--card-2); }
  .step:focus-visible { outline: 2px solid var(--accent); }
  .step :global(svg) { color: var(--text-3); flex: none; }
  .step .grow { flex: 1; min-width: 0; }
  .n { width: 8px; height: 8px; border-radius: 50%; background: var(--warn); flex: none; }
  .n.p1 { background: var(--bad); }
  .cats { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
  .cats li { display: grid; grid-template-columns: 110px 1fr auto; align-items: center; gap: 12px; }
  .cats .name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cbar { height: 8px; border-radius: 4px; background: var(--track); overflow: hidden; }
  .cbar i { display: block; height: 100%; border-radius: 4px; }
  .amt { min-width: 64px; text-align: right; font-weight: 600; }
  .compact > li { min-height: 36px; padding: 7px 0; }
  .when { width: 52px; color: var(--text-2); font-size: 12px; }
  .bar.thin { height: 4px; display: block; margin-top: 6px; }
  .quiet { color: var(--text-2); margin: 6px 0; display: flex; align-items: center; gap: 6px; }
  .quiet.good { color: var(--good); }
  .nudge { all: unset; box-sizing: border-box; display: flex; align-items: center; gap: 10px; width: 100%; margin-top: 16px; padding: 14px 18px; background: var(--accent-soft); border-radius: var(--radius); color: var(--text); cursor: default; }
  .nudge .grow { flex: 1; }
  .banner-c { margin-top: 14px; color: var(--warn); }
  .gear { display: none; }
  @media (max-width: 760px) {
    .gear { display: inline-grid; }
    .tiles { grid-template-columns: 1fr 1fr; gap: 10px; }
    .tile { padding: 14px 16px; }
    .tile .value { font-size: 20px; }
    .big { font-size: 40px; }
    .hero-card { padding: 20px; }
  }
</style>
