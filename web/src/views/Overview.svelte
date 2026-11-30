<script lang="ts">
  // Home is a brief, read top to bottom like a note from someone who looked at your money:
  // ask anything, then spending against a comparable period (with the purchases behind the
  // change and what's still pending), how net worth moved and why, and what to do next.
  // Every section opens into more detail.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast, type View } from "../lib/state.svelte";
  import Icon from "../components/Icon.svelte";
  import Md from "../components/Md.svelte";
  import AskBox from "../components/AskBox.svelte";
  import Expand from "../components/Expand.svelte";
  import PaceChart from "../components/PaceChart.svelte";

  const PERIODS = ["month", "month_yoy", "30d", "3m", "ytd"];
  let period = $state<string>(PERIODS.includes(ui.settings.compare_period) ? ui.settings.compare_period : "month");
  let b = $state<any>(null);
  let pace = $state<any>(null);
  let conflicts = $state(0);
  let allCats = $state(false);
  let allActions = $state(false);
  let showPending = $state(false);
  let hover = $state<any>(null);

  $effect(() => {
    ui.rev;
    const p = period;
    call("brief", { period: p }).then((r) => (b = r));
    call("pace", { period: p }).then((r) => (pace = r));
  });
  $effect(() => {
    ui.rev;
    call("conflicts").then((r: any) => (conflicts = r?.length ?? 0));
  });
  async function pick(p: string) {
    period = p;
    await call("set_setting", { key: "compare_period", value: p });
    ui.settings = { ...ui.settings, compare_period: p };
  }

  const sp = $derived(b?.spending);
  const nw = $derived(b?.net_worth);
  const cats = $derived(sp ? sp.categories.filter((c: any) => c.now > 0 || c.then > 0) : []);
  const barCats = $derived(sp ? sp.categories.filter((c: any) => c.now > 0) : []);
  const barTotal = $derived(barCats.reduce((s: number, c: any) => s + c.now, 0));
  const groups = $derived.by(() => {
    if (!nw) return [];
    const order = ["cash", "cards", "investments", "loans", "property"];
    return order
      .map((g) => ({ id: g, accounts: nw.accounts.filter((a: any) => a.group === g), ...nw.groups[g] }))
      .filter((g) => g.accounts.length);
  });
  const actions = $derived(b ? (allActions ? b.actions : b.actions.slice(0, 4)) : []);

  function signed(minor: number) {
    if (!minor) return "—";
    return (minor > 0 ? "+" : "−") + money(Math.abs(minor), { cents: true });
  }
  function openCategory(c: string) {
    ui.txnCategory = c;
    ui.view = "transactions";
  }
  function go(v: string) {
    ui.view = v as View;
  }
  function dueText(a: any) {
    if (a.days == null) return "";
    return a.days === 0 ? t("brief.dueToday") : a.days === 1 ? t("brief.dueTomorrow") : t("brief.dueIn", { n: a.days });
  }
  async function dismiss(a: any) {
    await call("dismiss_tip", { id: a.id });
    refresh();
  }
  async function act(a: any) {
    if (a.kind === "limit" && a.category && a.amount) {
      await call("put", { kind: "budget", value: { category: a.category, amount: a.amount, rollover: false } });
      toast(t("chg.budgetSet", { amount: money(a.amount, { cents: false }) }));
      refresh();
    } else if (a.view) go(a.view);
  }
  function actLabel(a: any) {
    if (a.kind === "limit" && a.amount) return t("chg.capAt", { amount: money(a.amount, { cents: false }) });
    return t("brief.act." + a.kind);
  }
</script>

<div class="brief">
  <header class="vh">
    <h1>{t("home.title")}</h1>
    <button class="icon-btn gear" aria-label={t("nav.settings")} onclick={() => (ui.view = "settings")}><Icon name="settings" size={20} /></button>
    <div class="seg period" role="group" aria-label={t("home.compare")}>
      {#each PERIODS as p}<button aria-pressed={period === p} onclick={() => pick(p)}>{t("cmpp." + p)}</button>{/each}
    </div>
  </header>

  <AskBox suggestions={b?.questions ?? []} />

  {#if b}
    <!-- Spending -->
    <section class="card part" aria-labelledby="h-spend">
      <header class="ph">
        <div><p class="kicker" id="h-spend">{t("brief.spending")}</p><p class="range">{sp.now_label} · {t("brief.vs")} {sp.then_label}</p></div>
        <button class="btn plain" onclick={() => go("spending")}>{t("brief.deeper")} <Icon name="chevron" size={12} /></button>
      </header>
      <Md text={sp.headline} cls="lead" />

      {#if barTotal > 0}
        <div class="stack" role="img" aria-label={t("brief.stackLabel")}>
          {#each barCats as c (c.category)}
            <button class="seg-b" style:flex-grow={c.now} style:background={c.color || "var(--series-1)"} aria-label="{c.name}: {money(c.now, { cents: true })}"
              onmouseenter={() => (hover = c)} onmouseleave={() => (hover = null)} onfocus={() => (hover = c)} onblur={() => (hover = null)} onclick={() => openCategory(c.category)}></button>
          {/each}
        </div>
        <p class="stack-tip faint" aria-live="polite">
          {#if hover}<b>{hover.name}</b> · {money(hover.now, { cents: true })} · {Math.round((hover.now / barTotal) * 100)}%{:else}{t("brief.stackHint")}{/if}
        </p>
      {/if}

      {#if cats.length}
        <div class="tbl">
          <table>
            <thead><tr><th>{t("brief.category")}</th><th class="num">{sp.now_range}</th><th class="num">{sp.then_label}</th><th class="num">{t("brief.change")}</th></tr></thead>
            <tbody>
              {#each allCats ? cats : cats.slice(0, 6) as c (c.category)}
                <tr class="click" onclick={() => openCategory(c.category)} tabindex="0" onkeydown={(e) => e.key === "Enter" && openCategory(c.category)}>
                  <td><span class="dot" style:background={c.color || "var(--text-3)"}></span>{c.name}</td>
                  <td class="num">{money(c.now, { cents: true })}{#if c.pending}<span class="pend">+{money(c.pending, { cents: true })} {t("brief.pending")}</span>{/if}</td>
                  <td class="num faint">{money(c.then, { cents: true })}</td>
                  <td class="num"><span class="chg" class:up={c.diff > 0} class:down={c.diff < 0}>{signed(c.diff)}</span></td>
                </tr>
              {/each}
            </tbody>
            <tfoot><tr><td>{t("brief.total")}</td><td class="num">{money(sp.now, { cents: true })}</td><td class="num faint">{money(sp.then, { cents: true })}</td><td class="num"><span class="chg" class:up={sp.diff > 0} class:down={sp.diff < 0}>{signed(sp.diff)}</span></td></tr></tfoot>
          </table>
        </div>
        {#if cats.length > 6}<button class="btn plain more" onclick={() => (allCats = !allCats)}>{allCats ? t("showLess") : t("brief.allCats", { n: cats.length })}</button>{/if}
      {/if}

      {#if sp.why}
        <div class="sub-part">
          <h4>{t("brief.drivers")}</h4>
          <Md text={sp.why} />
          {#if sp.drivers.length}
            <ul class="txns">
              {#each sp.drivers as x (x.id)}
                <li><button class="row-btn" onclick={() => openCategory(x.category)}><span class="grow"><b>{x.vendor}</b><span class="faint">&nbsp;· {x.category_name} · {x.when}</span></span><span class="num">{money(x.amount, { cents: true })}</span></button></li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}

      {#if sp.pending.total > 0}
        <div class="sub-part">
          <h4><Icon name="clock" size={14} /> {t("brief.pendingTitle")}</h4>
          <Md text={sp.pending.text} />
          <button class="btn plain" onclick={() => (showPending = !showPending)} aria-expanded={showPending}>{showPending ? t("showLess") : t("brief.seePending", { n: sp.pending.count })}</button>
          {#if showPending}
            <ul class="txns">
              {#each sp.pending.items as x (x.id)}<li><span class="grow"><b>{x.vendor}</b><span class="faint">&nbsp;· {x.category_name} · {x.when}</span></span><span class="num">{money(x.amount, { cents: true })}</span></li>{/each}
            </ul>
          {/if}
        </div>
      {/if}

      {#if pace}
        <details class="sub-part">
          <summary><h4>{t("brief.dayByDay")}</h4></summary>
          <Expand title={t("chart.paceTitle")}>
            {#snippet children(big)}
              <PaceChart now={pace.now} then={pace.then} {big} height={200} nowLabel={t("cmpp.nowLabel." + period)} thenLabel={t("period.then." + period)} />
              {#if big}<p class="faint">{t("chart.paceHelp")}</p>{/if}
            {/snippet}
          </Expand>
        </details>
      {/if}
    </section>

    <!-- Net worth -->
    <section class="card part" aria-labelledby="h-nw">
      <header class="ph">
        <div><p class="kicker" id="h-nw">{t("brief.netWorth")}</p><p class="range">{t("brief.lastWeek")}</p></div>
        <button class="btn plain" onclick={() => go("accounts")}>{t("brief.deeper")} <Icon name="chevron" size={12} /></button>
      </header>
      <span class="sr-only" data-nw>{money(nw.net)}</span>
      <Md text={nw.headline} cls="lead" />
      <Md text={nw.why} />
      <div class="groups">
        {#each groups as g (g.id)}
          <div class="group">
            <ul class="accts">
              {#each g.accounts as a (a.id)}
                <li>
                  <span class="grow"><span class="name">{a.name}</span>
                    {#if a.utilization != null}
                      <span class="util"><span class="meter" class:hi={a.utilization >= 30}><i style:width="{Math.min(100, a.utilization)}%"></i><s style:left="30%"></s></span><span class="faint">{t("brief.used", { pct: a.utilization, limit: money(a.limit, { cents: false }) })}</span></span>
                    {/if}
                  </span>
                  <span class="num">{money(a.value, { cents: true })}</span>
                  <span class="num wk"><span class="chg" class:up={a.change > 0} class:down={a.change < 0}>{signed(a.change)}</span></span>
                </li>
              {/each}
            </ul>
            {#if g.accounts.length > 1}
              <p class="subtotal"><span class="grow">{t("brief.group." + g.id)}</span><span class="num">{money(g.value, { cents: true })}</span><span class="num wk"><span class="chg" class:up={g.change > 0} class:down={g.change < 0}>{signed(g.change)}</span></span></p>
            {/if}
          </div>
        {/each}
      </div>
      {#if nw.utilization != null && nw.card_limit > 0}
        <p class="faint small">{t("brief.utilTotal", { pct: nw.utilization, limit: money(nw.card_limit, { cents: false }) })}</p>
      {/if}
    </section>

    <!-- What to do -->
    <section class="card part" aria-labelledby="h-do">
      <header class="ph">
        <div><p class="kicker" id="h-do">{t("brief.todo")}</p><p class="range">{t("brief.todoHelp")}</p></div>
        <button class="btn plain" onclick={() => go("insights")}>{t("brief.moreAdvice")} <Icon name="chevron" size={12} /></button>
      </header>
      {#if b.actions.length}
        <ol class="actions">
          {#each actions as a (a.id)}
            <li class="act k-{a.kind}">
              <span class="ic"><Icon name={a.icon} size={16} /></span>
              <div class="grow">
                <div class="at"><span class="title">{a.title}</span>{#if a.due && a.days != null}<span class="due" class:soon={a.days <= 7}>{dueText(a)}</span>{/if}</div>
                <Md text={a.detail} cls="ad" />
                {#if a.items?.length}
                  <ul class="mini">{#each a.items as x}<li><span class="grow">{x.name}</span><span class="faint">{x.when}</span><span class="num">{money(x.amount, { cents: true })}</span></li>{/each}</ul>
                {/if}
                <div class="row acts">
                  <button class="btn" onclick={() => act(a)}>{actLabel(a)}</button>
                  <button class="btn plain" onclick={() => dismiss(a)}>{t("brief.dismiss")}</button>
                </div>
              </div>
            </li>
          {/each}
        </ol>
        {#if b.actions.length > 4}<button class="btn plain more" onclick={() => (allActions = !allActions)}>{allActions ? t("showLess") : t("brief.moreActions", { n: b.actions.length - 4 })}</button>{/if}
      {:else}
        <p class="quiet"><Icon name="check" size={14} /> {t("brief.nothingToDo")}</p>
      {/if}
    </section>

    {#if conflicts}
      <p class="banner-c row"><Icon name="warn" /> {t("conflicts", { n: conflicts })} <button class="btn plain" onclick={() => go("settings")}>{t("review")}</button></p>
    {/if}
  {/if}
</div>

<style>
  :global(.content) > .brief { max-width: 860px; margin: 0 auto; display: grid; gap: 16px; }
  .brief { grid-template-columns: minmax(0, 1fr); }
  .brief > :global(*) { min-width: 0; }
  .brief > header { margin-bottom: 0; }
  .period button { padding: 4px 12px; white-space: nowrap; }
  .gear { display: none; }
  .small { font-size: 12px; }
  .part { padding: 22px 26px; }
  .ph { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; margin-bottom: 8px; }
  .kicker { margin: 0; font-size: 12px; font-weight: 650; letter-spacing: .05em; text-transform: uppercase; color: var(--text-3); }
  .range { margin: 2px 0 0; color: var(--text-2); font-size: 13px; }
  .part :global(.lead) { font-size: 18px; line-height: 1.5; margin: 4px 0 12px; }
  .part :global(p) { line-height: 1.6; }
  .part :global(b) { font-weight: 650; }
  .stack { display: flex; gap: 2px; height: 26px; margin: 14px 0 4px; }
  .seg-b { all: unset; flex-basis: 0; min-width: 3px; cursor: pointer; }
  .seg-b:first-child { border-radius: 6px 0 0 6px; } .seg-b:last-child { border-radius: 0 6px 6px 0; }
  .seg-b:hover, .seg-b:focus-visible { filter: brightness(1.1); outline: 2px solid var(--text); outline-offset: 1px; }
  .stack-tip { font-size: 12.5px; margin: 0 0 6px; min-height: 18px; }
  .tbl { overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; font-size: 14px; }
  th { text-align: left; font-weight: 600; color: var(--text-3); font-size: 12px; padding: 8px; border-bottom: 0.5px solid var(--line-strong); white-space: nowrap; }
  td { padding: 9px 8px; border-bottom: 0.5px solid var(--line); vertical-align: top; }
  tfoot td { font-weight: 650; border-bottom: 0; }
  tr.click { cursor: pointer; } tr.click:hover td, tr.click:focus-visible td { background: var(--card-2); }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .dot { display: inline-block; width: 9px; height: 9px; border-radius: 3px; margin-right: 8px; }
  .pend { display: block; font-size: 11.5px; color: var(--text-3); }
  .chg.up::before { content: "▲ "; color: var(--series-2); font-size: 10px; }
  .chg.down::before { content: "▼ "; color: var(--series-1); font-size: 10px; }
  .more { margin-top: 6px; }
  .sub-part { border-top: 0.5px solid var(--line); margin-top: 14px; padding-top: 12px; }
  .sub-part h4 { margin: 0 0 4px; font-size: 14px; display: flex; align-items: center; gap: 6px; }
  .sub-part :global(p) { margin: 4px 0 6px; }
  details summary { list-style: none; cursor: pointer; }
  details summary::-webkit-details-marker { display: none; }
  details summary h4::after { content: "›"; margin-left: 4px; color: var(--text-3); transition: transform .15s; display: inline-block; }
  details[open] summary h4::after { transform: rotate(90deg); }
  details[open] summary { margin-bottom: 10px; }
  .txns, .accts, .mini { list-style: none; padding: 0; margin: 6px 0 0; }
  .txns li { display: flex; border-bottom: 0.5px solid var(--line); }
  .txns li > span.grow, .txns li > .num { padding: 8px 0; }
  .row-btn { all: unset; display: flex; width: 100%; padding: 8px 0; cursor: pointer; gap: 10px; }
  .row-btn:hover .grow b { color: var(--accent); }
  .txns li > span.grow { flex: 1; }
  .grow { flex: 1; min-width: 0; }
  .groups { display: grid; gap: 4px; margin-top: 8px; }
  .accts li, .subtotal { display: flex; align-items: center; gap: 12px; padding: 9px 0; border-bottom: 0.5px solid var(--line); }
  .subtotal { margin: 0; font-weight: 650; border-bottom: 0.5px solid var(--line-strong); }
  .wk { width: 112px; font-size: 13px; color: var(--text-2); }
  .name { display: block; }
  .util { display: flex; align-items: center; gap: 8px; font-size: 12px; margin-top: 4px; }
  .meter { position: relative; display: block; width: 120px; height: 6px; border-radius: 3px; background: var(--track); overflow: visible; }
  .meter i { position: absolute; inset: 0 auto 0 0; border-radius: 3px; background: var(--series-1); }
  .meter.hi i { background: var(--warn); }
  .meter s { position: absolute; top: -3px; bottom: -3px; width: 1.5px; background: var(--text-3); }
  .actions { list-style: none; padding: 0; margin: 4px 0 0; display: grid; gap: 4px; }
  .act { display: flex; gap: 12px; padding: 14px 0; border-bottom: 0.5px solid var(--line); }
  .act:last-child { border-bottom: 0; }
  .ic { width: 30px; height: 30px; border-radius: 9px; display: grid; place-items: center; flex: none; background: var(--accent-soft); color: var(--accent); }
  .k-over .ic, .k-pending .ic, .k-util .ic { background: color-mix(in srgb, var(--warn) 16%, transparent); color: var(--warn); }
  .at { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; }
  .title { font-weight: 650; font-size: 15px; }
  .due { font-size: 12px; padding: 1px 8px; border-radius: 999px; background: var(--card-2); color: var(--text-2); border: 0.5px solid var(--line); }
  .due.soon { color: var(--warn); border-color: color-mix(in srgb, var(--warn) 40%, transparent); }
  .act :global(.ad) { margin: 4px 0 0; color: var(--text-2); font-size: 14px; }
  .act :global(.ad b) { color: var(--text); }
  .mini li { display: flex; gap: 12px; font-size: 13px; padding: 4px 0; color: var(--text-2); }
  .acts { margin-top: 10px; gap: 8px; }
  .quiet { color: var(--good); display: flex; align-items: center; gap: 6px; }
  .banner-c { color: var(--warn); }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  @media (max-width: 760px) {
    .gear { display: inline-grid; }
    .period { flex-basis: 100%; overflow-x: auto; }
    .part { padding: 18px 16px; }
    .part :global(.lead) { font-size: 16px; }
    .wk { width: 92px; }
    .meter { width: 80px; }
    th:nth-child(3), td:nth-child(3) { display: none; }
  }
</style>
