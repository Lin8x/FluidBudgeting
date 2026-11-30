<script lang="ts">
  import { call } from "../lib/core";
  import { money, day, monthName } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui } from "../lib/state.svelte";
  import LineChart from "../components/LineChart.svelte";
  import Columns from "../components/Columns.svelte";
  import BarList from "../components/BarList.svelte";
  import Icon from "../components/Icon.svelte";

  let o = $state<any>(null);
  $effect(() => {
    ui.rev;
    call("overview").then((r) => (o = r));
  });
  const history = $derived(o ? o.history.map((h: any) => ({ x: h.id, y: h.assets + h.liabilities })) : []);
  const change = $derived(history.length > 1 ? history[history.length - 1].y - history[0].y : 0);
  const vsPrev = $derived(o ? o.month.spent - o.prev_to_date_spent : 0);
</script>

<header class="vh"><h1>{t("nav.overview")}</h1>
  {#if ui.lastAuto}<span class="faint">{t("updatedAgo", { when: new Date(ui.lastAuto).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }) })}</span>{/if}
</header>

{#if o}
  <div class="grid cols-3">
    <section class="card span2" aria-labelledby="nw">
      <header><h3 id="nw">{t("netWorth")}</h3>{#if change}<span class="chip {change >= 0 ? 'good' : 'bad'}">{money(change, { sign: true, compact: true })} {t("sinceStart")}</span>{/if}</header>
      <div class="hero num">{money(o.net_worth.net, { cents: false })}</div>
      <div class="row wrap kpis">
        <div class="kpi"><span class="label">{t("assets")}</span><span class="value num">{money(o.net_worth.assets, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("debts")}</span><span class="value num">{money(o.net_worth.liabilities, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("investments")}</span><span class="value num">{money(o.net_worth.investments, { compact: true })}</span></div>
      </div>
      <LineChart points={history} label={t("chart.netWorth")} xfmt={(x) => day(x)} />
    </section>

    <section class="card" aria-labelledby="mo">
      <header><h3 id="mo">{t("thisMonth")}</h3><span class="faint">{monthName(o.today.slice(0, 7))}</span></header>
      <div class="hero num">{money(o.month.spent, { cents: false })}</div>
      <p class="muted">
        {#if vsPrev > 0}<span class="bad">{money(vsPrev, { compact: true })} {t("moreThanLast")}</span>
        {:else if vsPrev < 0}<span class="good">{money(-vsPrev, { compact: true })} {t("lessThanLast")}</span>
        {:else}{t("sameAsLast")}{/if}
      </p>
      <div class="row kpis">
        <div class="kpi"><span class="label">{t("income")}</span><span class="value num good">{money(o.month.income, { compact: true })}</span></div>
        <div class="kpi"><span class="label">{t("left")}</span><span class="value num">{money(o.month.net, { compact: true })}</span></div>
      </div>
      {#if o.insights.length}
        <ul class="list insights">
          {#each o.insights as i}
            <li><Icon name={i.kind === "subs" ? "repeat" : "warn"} /><span class="grow">{i.text}</span><strong class="num">{money(i.amount, { compact: true })}</strong></li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="card" aria-labelledby="big">
      <header><h3 id="big">{t("biggestPayments")}</h3><button class="btn plain" onclick={() => (ui.view = "spending")}>{t("seeAll")}</button></header>
      {#if o.month.biggest.length}
        <ul class="list">
          {#each o.month.biggest.slice(0, 6) as b}
            <li><span class="grow"><div class="title">{b.vendor_name || b.payee}</div><div class="sub">{day(b.date)}</div></span><strong class="num">{money(b.amount)}</strong></li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("noSpending")}</p>{/if}
    </section>

    <section class="card" aria-labelledby="cat">
      <header><h3 id="cat">{t("topCategories")}</h3></header>
      {#if o.month.by_category.length}
        <BarList items={o.month.by_category.slice(0, 6)} total={o.month.spent} onpick={() => (ui.view = "spending")} />
      {:else}<p class="empty">{t("noSpending")}</p>{/if}
    </section>

    <section class="card" aria-labelledby="bud">
      <header><h3 id="bud">{t("nav.budgets")}</h3><button class="btn plain" onclick={() => (ui.view = "budgets")}>{t("manage")}</button></header>
      {#if o.budgets.length}
        <ul class="list">
          {#each o.budgets.slice(0, 5) as b}
            <li><span class="grow">
              <span class="row"><span class="title">{b.name}</span><span class="spacer"></span><span class="num {b.over ? 'bad' : ''}">{money(b.spent, { compact: true })} / {money(b.limit + b.carried, { compact: true })}</span></span>
              <span class="bar"><i style:width="{Math.min(100, (b.spent / Math.max(1, b.limit + b.carried)) * 100)}%" style:background={b.over ? "var(--bad)" : undefined}></i></span>
            </span></li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("noBudgets")} <button class="btn plain" onclick={() => (ui.view = "budgets")}>{t("addBudget")}</button></p>{/if}
    </section>

    <section class="card span2" aria-labelledby="trend">
      <header><h3 id="trend">{t("chart.monthly")}</h3></header>
      <Columns data={o.monthly} />
    </section>

    <section class="card" aria-labelledby="rec">
      <header><h3 id="rec">{t("upcoming")}</h3></header>
      {#if o.recurring.length}
        <ul class="list">
          {#each o.recurring.slice(0, 6) as r}
            <li><Icon name="calendar" /><span class="grow"><div class="title">{r.name}</div><div class="sub">{day(r.next)} · {t("every", { n: r.every_days })}</div></span><span class="num">{money(r.amount)}</span></li>
          {/each}
        </ul>
      {:else}<p class="empty">{t("noRecurring")}</p>{/if}
    </section>
  </div>
  {#if o.conflicts}
    <p class="banner-c row"><Icon name="warn" /> {t("conflicts", { n: o.conflicts })} <button class="btn plain" onclick={() => (ui.view = "settings")}>{t("review")}</button></p>
  {/if}
{/if}

<style>
  .span2 { grid-column: span 2; }
  @media (max-width: 1100px) { .span2 { grid-column: span 2; } }
  @media (max-width: 760px) { .span2 { grid-column: auto; } }
  .kpis { gap: 26px; margin: 12px 0; }
  .insights { margin-top: 8px; }
  .insights :global(svg) { color: var(--warn); }
  p { margin: 4px 0; }
  .banner-c { margin-top: 14px; color: var(--warn); }
</style>
