<script lang="ts">
  // Home tells the story of your money for the period you pick, in plain words, with the
  // chart, what changed and what to do about it up front. Detail opens on click.
  import { call } from "../lib/core";
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast, type View } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import Icon from "../components/Icon.svelte";
  import Expand from "../components/Expand.svelte";
  import PaceChart from "../components/PaceChart.svelte";
  import ChangeList from "../components/ChangeList.svelte";

  const PERIODS = ["month", "month_yoy", "30d", "3m", "ytd"];
  let period = $state<string>(PERIODS.includes(ui.settings.compare_period) ? ui.settings.compare_period : "month");
  let d = $state<any>(null);
  let cmp = $state<any>(null);
  let pace = $state<any>(null);
  let allRecs = $state(false);

  $effect(() => {
    ui.rev;
    call("dashboard").then((r) => (d = r));
  });
  $effect(() => {
    ui.rev;
    const p = period;
    call("compare", { period: p }).then((r) => (cmp = r));
    call("pace", { period: p }).then((r) => (pace = r));
  });
  async function pick(p: string) {
    period = p;
    await call("set_setting", { key: "compare_period", value: p });
    ui.settings = { ...ui.settings, compare_period: p };
  }

  const story = $derived.by(() => {
    if (!cmp) return null;
    const s = cmp.spent;
    const ups = cmp.categories.filter((c: any) => c.change.diff > 0).sort((a: any, b: any) => b.change.diff - a.change.diff);
    const downs = cmp.categories.filter((c: any) => c.change.diff < 0).sort((a: any, b: any) => a.change.diff - b.change.diff);
    const comparable = cmp.complete && s.then > 0;
    const pct = comparable && s.pct != null ? Math.abs(s.pct) : null;
    const tone = !comparable ? "none" : s.pct > 5 ? "up" : s.pct < -5 ? "down" : "same";
    return { s, up: ups[0], down: downs[0], comparable, pct, tone };
  });

  const glance = $derived.by(() => {
    if (!d) return null;
    const [y, m] = d.today.split("-").map(Number);
    const days = new Date(y, m, 0).getDate();
    const monthEnd = `${d.today.slice(0, 8)}${String(days).padStart(2, "0")}`;
    const billsDue = (d.upcoming ?? []).filter((r: any) => r.next <= monthEnd).reduce((s: number, r: any) => s + r.amount, 0);
    const income = Math.max(d.flow.income, d.month.income);
    return { income, left: income - d.month.spent - billsDue, billsDue };
  });

  type Rec = { id: string; kind: "spend" | "step" | "tip"; title: string; why: string; impact?: number; action?: () => void; actionLabel?: string; url?: string };
  const recs = $derived.by((): Rec[] => {
    if (!d || !cmp) return [];
    const out: Rec[] = [];
    const spanDays = (a: string, b: string) => (new Date(b + "T12:00").getTime() - new Date(a + "T12:00").getTime()) / 864e5 + 1;
    if (cmp.complete) {
      for (const c of cmp.categories) {
        const ch = c.change;
        if (ch.then <= 0 || ch.diff < Math.max(3000, ch.then * 0.15) || ["housing", "taxes", "income", "transfer", "utilities", "insurance", "health", "childcare", "education"].includes(c.category)) continue;
        const usual = Math.max(1000, Math.round(((ch.then / spanDays(cmp.then.from, cmp.then.to)) * 30.4) / 1000) * 1000);
        const has = d.budgets.find((b: any) => b.category === c.category);
        out.push({
          id: "up_" + c.category, kind: "spend",
          title: t("rec.upTitle", { name: c.name, diff: money(ch.diff, { cents: false }), pct: ch.pct != null ? Math.round(ch.pct) : "" }),
          why: t("rec.upWhy", { now: money(ch.now, { cents: false }), then: money(ch.then, { cents: false }), label: t("period.inline." + period) }),
          impact: ch.diff * (12 * 30.4 / spanDays(cmp.now.from, cmp.now.to)),
          action: has ? () => (ui.view = "budgets") : async () => { await call("put", { kind: "budget", value: { category: c.category, amount: usual, rollover: false } }); toast(t("chg.budgetSet", { amount: money(usual, { cents: false }) })); refresh(); },
          actionLabel: has ? t("chg.editBudget") : t("chg.capAt", { amount: money(usual, { cents: false }) }),
        });
        if (out.length >= 3) break;
      }
    }
    for (const s of d.suggestions ?? []) {
      if (s.id === "lifestyle" || (s.id === "profile" && !d.profile.state)) continue;
      out.push({ id: s.id, kind: "step", title: s.title, why: s.detail, impact: s.impact, action: s.action ? () => go(s.action) : undefined, actionLabel: t("dash.open") });
    }
    for (const tp of (d.tips ?? []).filter((x: any) => x.saves > 0).slice(0, 4)) {
      out.push({ id: "tip_" + tp.id, kind: "tip", title: tp.title, why: tp.detail, impact: tp.saves, url: tp.url });
    }
    return out;
  });

  const debt = $derived(d ? (d.debts?.total ?? -d.net_worth.liabilities) : 0);
  const attention = $derived(d ? d.budgets.filter((b: any) => b.over || b.spent > b.pace).slice(0, 3) : []);
  const goals = $derived(d?.goals ? d.goals.filter((g: any) => !g.archived).slice(0, 3) : []);

  const esc = (x: string) => x.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

  function go(v: string) {
    if (v === "profile" || v === "settings") {
      ui.settingsSection = v === "profile" ? "profile" : "features";
      ui.view = "settings";
    } else ui.view = v as View;
  }
</script>

<header class="vh">
  <h1>{t("home.title")}</h1>
  <button class="icon-btn gear" aria-label={t("nav.settings")} onclick={() => (ui.view = "settings")}><Icon name="settings" size={20} /></button>
  <div class="seg period" role="group" aria-label={t("home.compare")}>
    {#each PERIODS as p}<button aria-pressed={period === p} onclick={() => pick(p)}>{t("cmpp." + p)}</button>{/each}
  </div>
</header>

{#if d && story && glance}
  <section class="card story tone-{story.tone}">
    <div class="words">
      <p class="kicker">{t("story.kicker." + period)}</p>
      <p class="headline">
        {@html t("story.spent", { amount: `<b>${money(story.s.now, { cents: false })}</b>`, when: t("story.when." + period) })}
        {#if story.comparable}
          {@html t(story.tone === "up" ? "story.more" : story.tone === "down" ? "story.less" : "story.same", { diff: story.tone === "same" ? `${story.s.diff >= 0 ? "+" : "−"}${story.pct}%` : `<b class="${story.tone === "up" ? "bad" : "good"}">${money(Math.abs(story.s.diff), { cents: false })} (${story.pct}%)</b>`, then: t("period.inline." + period) })}
        {/if}
      </p>
      {#if !story.comparable}<p class="sub">{t("story.noCompare")}</p>{/if}
      <ul class="facts">
        {#if story.comparable && story.up}<li><span class="ar bad">▲</span><span>{@html t("story.biggestUp", { name: esc(story.up.name), amount: money(story.up.change.diff, { cents: false }) })}</span></li>{/if}
        {#if story.comparable && story.down}<li><span class="ar good">▼</span><span>{@html t("story.biggestDown", { name: esc(story.down.name), amount: money(-story.down.change.diff, { cents: false }) })}</span></li>{/if}
        {#if glance.income > 0}<li><span class="ar">●</span><span>{@html t(glance.left >= 0 ? "story.left" : "story.overIncome", { amount: money(Math.abs(glance.left), { cents: false }) })}{#if glance.billsDue}&nbsp;<span class="faint">{t("story.afterBills", { amount: money(glance.billsDue, { cents: false }) })}</span>{/if}</span></li>{/if}
      </ul>
    </div>
    <div class="chart">
      {#if pace}
        <Expand title={t("chart.paceTitle")}>
          {#snippet children(big)}
            <PaceChart now={pace.now} then={pace.then} {big} height={210} nowLabel={t("cmpp.nowLabel." + period)} thenLabel={t("period.then." + period)} />
            {#if big}<p class="faint small">{t("chart.paceHelp")}</p>{/if}
          {/snippet}
        </Expand>
      {/if}
    </div>
  </section>

  <div class="grid two">
    <section class="card">
      <header><div><h3>{t("home.changed")}</h3><p class="faint small">{t("home.changedHelp")}</p></div></header>
      {#if cmp && cmp.categories.length}
        <ChangeList {cmp} budgets={d.budgets} tips={d.tips ?? []} />
      {:else}<p class="quiet">{t("noSpending")}</p>{/if}
    </section>

    <section class="card">
      <header><div><h3>{t("home.recs")}</h3><p class="faint small">{t("home.recsHelp")}</p></div></header>
      {#if recs.length}
        <ul class="recs">
          {#each allRecs ? recs : recs.slice(0, 3) as r (r.id)}
            <li class="rec {r.kind}">
              <span class="ic"><Icon name={r.kind === "spend" ? "trend" : r.kind === "tip" ? "sparkle" : "target"} size={16} /></span>
              <div class="grow">
                <div class="title">{r.title}</div>
                <div class="why">{r.why}</div>
                <div class="row wrap acts">
                  {#if r.impact && r.impact > 0}<span class="save num">{t("rec.saves", { amount: money(r.impact, { compact: true, cents: false }) })}</span>{/if}
                  <span class="spacer"></span>
                  {#if r.url}<button class="btn" onclick={() => openExternal(r.url!)}>{t("dash.learn")}</button>{/if}
                  {#if r.action}<button class="btn {r.kind === 'spend' ? 'primary' : ''}" onclick={r.action}>{r.actionLabel}</button>{/if}
                </div>
              </div>
            </li>
          {/each}
        </ul>
        {#if recs.length > 3}<button class="btn plain" onclick={() => (allRecs = !allRecs)}>{allRecs ? t("showLess") : t("showMore", { n: recs.length - 3 })}</button>{/if}
      {:else}<p class="quiet good"><Icon name="check" /> {t("home.noRecs")}</p>{/if}
    </section>
  </div>

  <div class="tiles">
    {#if d.features.net_worth}
      <button class="card tile" onclick={() => go("accounts")}>
        <span class="label">{t("netWorth")}</span>
        <span class="value num" data-nw>{money(d.net_worth.net, { cents: false })}</span>
        <span class="explain">{t("tile.nw")}</span>
        {#if d.real_change}<span class="sub {d.real_change.nominal >= 0 ? 'good' : 'bad'}">{money(d.real_change.nominal, { sign: true, compact: true })} {t("home.thisYear")}</span>{/if}
      </button>
    {/if}
    <button class="card tile" onclick={() => go("accounts")}>
      <span class="label">{t("dash.liquid")}</span>
      <span class="value num">{money(d.liquid, { cents: false })}</span>
      <span class="explain">{t("tile.cash")}</span>
      {#if d.stats.runway_months != null}<span class="sub">{t("home.runway", { n: d.stats.runway_months })}</span>{/if}
    </button>
    <button class="card tile" onclick={() => go(d.debts ? "insights" : "accounts")}>
      <span class="label">{t("debts")}</span>
      <span class="value num">{money(debt, { cents: false })}</span>
      <span class="explain">{t("tile.debt")}</span>
      {#if d.debts?.monthly_interest}<span class="sub bad">{t("home.interest", { amount: money(d.debts.monthly_interest, { cents: false }) })}</span>{:else}<span class="sub">{t("home.noInterest")}</span>{/if}
    </button>
    {#if d.score != null}
      <button class="card tile" onclick={() => go("insights")}>
        <span class="label">{t("dash.score")}</span>
        <span class="value num">{d.score}<span class="of">/100</span></span>
        <span class="explain">{t("tile.score")}</span>
        <span class="sub {d.score >= 75 ? 'good' : d.score >= 50 ? 'warn' : 'bad'}">{t(d.score >= 75 ? "dash.scoreGood" : d.score >= 50 ? "dash.scoreOk" : "dash.scoreLow")}</span>
      </button>
    {/if}
  </div>

  <div class="grid cols-3">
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
      {#if !d.budgets.length}<p class="quiet">{t("noBudgets")}</p>
      {:else if attention.length}
        <ul class="list compact">
          {#each attention as b}<li><span class="grow title">{b.name}</span><span class="num {b.over ? 'bad' : 'warn'}">{b.over ? t("home.overBy", { amount: money(-b.remaining, { cents: false }) }) : t("home.aheadOfPace")}</span></li>{/each}
        </ul>
      {:else}<p class="quiet good"><Icon name="check" size={14} /> {t("home.budgetsOk", { n: d.budgets.length })}</p>{/if}
    </section>
    {#if d.goals}
      <section class="card">
        <header><h3>{t("nav.goals")}</h3><button class="btn plain" onclick={() => go("goals")}>{goals.length ? t("manage") : t("goals.add")}</button></header>
        {#if goals.length}
          <ul class="list compact">
            {#each goals as g (g.id)}
              <li><span class="grow"><span class="row"><span class="title">{g.name}</span><span class="spacer"></span><span class="faint small num">{Math.round(g.progress)}%</span></span>
                <span class="bar thin"><i style:width="{Math.min(100, g.progress)}%"></i></span></span></li>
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
  .period button { padding: 4px 12px; white-space: nowrap; }
  .gear { display: none; }
  .story { display: grid; grid-template-columns: minmax(280px, 5fr) 7fr; gap: 28px; padding: 26px 28px; margin-bottom: 16px; position: relative; overflow: hidden; }
  .story::before { content: ""; position: absolute; inset: 0 auto 0 0; width: 4px; background: var(--series-1); }
  .story.tone-up::before { background: var(--series-2); }
  .story.tone-down::before { background: var(--good); }
  .words { display: flex; flex-direction: column; justify-content: center; }
  .kicker { margin: 0 0 6px; font-size: 12px; font-weight: 650; letter-spacing: .04em; text-transform: uppercase; color: var(--text-3); }
  .headline { margin: 0; font-size: 22px; line-height: 1.35; font-weight: 500; letter-spacing: -0.01em; }
  .headline :global(b) { font-weight: 700; }
  .headline :global(b.bad) { color: var(--bad); } .headline :global(b.good) { color: var(--good); }
  .sub { margin: 8px 0 0; color: var(--text-2); }
  .facts { list-style: none; margin: 16px 0 0; padding: 0; display: grid; gap: 8px; color: var(--text-2); }
  .facts li { display: flex; gap: 8px; align-items: baseline; }
  .facts :global(b) { color: var(--text); font-weight: 600; }
  .ar { font-size: 10px; width: 12px; color: var(--text-3); }
  .ar.bad { color: var(--bad); } .ar.good { color: var(--good); }
  .chart { min-width: 0; }
  .two { grid-template-columns: 7fr 5fr; margin-bottom: 16px; }
  .card > header h3 { margin: 0; }
  .card > header p { margin: 2px 0 0; }
  .recs { list-style: none; margin: 0 0 4px; padding: 0; display: grid; gap: 10px; }
  .rec { display: flex; gap: 12px; padding: 12px; border-radius: 12px; background: var(--card-2); border: 0.5px solid var(--line); }
  .rec .ic { width: 30px; height: 30px; border-radius: 9px; display: grid; place-items: center; flex: none; background: var(--accent-soft); color: var(--accent); }
  .rec.spend .ic { background: color-mix(in srgb, var(--series-2) 16%, transparent); color: var(--series-2); }
  .rec.tip .ic { background: color-mix(in srgb, var(--good) 14%, transparent); color: var(--good); }
  .rec .grow { flex: 1; min-width: 0; }
  .rec .title { font-weight: 600; }
  .rec .why { color: var(--text-2); font-size: 13px; margin-top: 2px; }
  .acts { margin-top: 8px; gap: 8px; }
  .save { color: var(--good); font-weight: 600; font-size: 12.5px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 16px; margin-bottom: 16px; }
  .tile { all: unset; box-sizing: border-box; display: grid; gap: 3px; align-content: start; background: var(--card); border: 0.5px solid var(--line); border-radius: var(--radius); box-shadow: var(--shadow); padding: 18px 20px; cursor: default; }
  .tile:hover { border-color: var(--line-strong); }
  .tile:focus-visible { outline: 2px solid var(--accent); }
  .label { font-size: 13px; color: var(--text-2); font-weight: 550; }
  .tile .value { font-size: 26px; font-weight: 700; letter-spacing: -0.02em; }
  .tile .of { font-size: 14px; color: var(--text-3); font-weight: 500; margin-left: 2px; }
  .explain { font-size: 12px; color: var(--text-3); }
  .tile .sub { font-size: 12.5px; color: var(--text-2); margin-top: 4px; }
  .tile .sub.good { color: var(--good); } .tile .sub.bad { color: var(--bad); } .tile .sub.warn { color: var(--warn); }
  .compact > li { min-height: 36px; padding: 7px 0; }
  .when { width: 52px; color: var(--text-2); font-size: 12px; }
  .bar.thin { height: 4px; display: block; margin-top: 6px; }
  .quiet { color: var(--text-2); margin: 6px 0; display: flex; align-items: center; gap: 6px; }
  .quiet.good { color: var(--good); }
  .nudge { all: unset; box-sizing: border-box; display: flex; align-items: center; gap: 10px; width: 100%; margin-top: 16px; padding: 14px 18px; background: var(--accent-soft); border-radius: var(--radius); color: var(--text); cursor: default; }
  .nudge .grow { flex: 1; }
  .banner-c { margin-top: 14px; color: var(--warn); }
  @media (max-width: 1000px) { .story, .two { grid-template-columns: 1fr; } }
  @media (max-width: 760px) {
    .gear { display: inline-grid; }
    .period { flex-basis: 100%; overflow-x: auto; }
    .story { padding: 20px; }
    .headline { font-size: 19px; }
    .tiles { grid-template-columns: 1fr 1fr; gap: 10px; }
    .tile { padding: 14px 16px; }
    .tile .value { font-size: 20px; }
    .explain { display: none; }
  }
</style>
