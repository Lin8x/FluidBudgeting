<script lang="ts">
  // Home is a brief, read top to bottom like a note from someone who looked at your money:
  // ask anything, then spending against a comparable period (with the purchases behind the
  // change and what's still pending), how net worth moved and why, and what to do next.
  // Every section opens into more detail.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast, setHide, type View } from "../lib/state.svelte";
  import Icon from "../components/Icon.svelte";
  import Md from "../components/Md.svelte";
  import AskBox from "../components/AskBox.svelte";
  import Expand from "../components/Expand.svelte";
  import PaceChart from "../components/PaceChart.svelte";
  import { toneColor, toneWeight } from "../lib/tone";
  import { countUp } from "../lib/motion";
  import TypeBar from "../components/TypeBar.svelte";
  import MixRec from "../components/MixRec.svelte";
  const whole = (v: number) => money(v, { cents: false });

  const PERIODS = ["month", "month_yoy", "30d", "3m", "ytd"];
  let period = $state<string>(PERIODS.includes(ui.settings.compare_period) ? ui.settings.compare_period : "month");
  let b = $state<any>(null);
  let pace = $state<any>(null);
  let conflicts = $state(0);
  let allCats = $state(false);
  let allActions = $state(false);
  let showPending = $state(false);
  let hover = $state<any>(null);
  let mix = $state<any>(null);
  // The two suggestions from the account mix worth the most (or that need you first).
  const topMoves = $derived(mix ? mix.recs.filter((r: any) => r.tier <= 2 && (r.gain > 0 || r.action === "review" || r.action === "tag_emergency")).slice(0, 2) : []);

  $effect(() => {
    ui.rev;
    const p = period;
    call("brief", { period: p }).then((r) => (b = r));
    call("pace", { period: p }).then((r) => (pace = r));
    call("account_mix").then((m) => (mix = m)).catch(() => (mix = null));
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
  // Spending: up is bad. Use the percent when there's a full comparison, else dollars.
  const spendTone = (c: { diff: number; pct: number | null }) => (c.pct != null ? toneColor(c.pct, 60, false) : toneColor(c.diff, 20000, false));
  const acctTone = (a: { change: number; value: number }) => toneColor(a.change, Math.max(5000, Math.abs(a.value) * 0.06));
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
    <button class="icon-btn eye" aria-pressed={ui.hideAmounts} aria-label={ui.hideAmounts ? t("showAmounts") : t("hideAmounts")} title={ui.hideAmounts ? t("showAmounts") : t("hideAmounts")} onclick={() => { setHide(!ui.hideAmounts); if (ui.hideAmounts) toast(t("hideAmountsTap")); }}><Icon name={ui.hideAmounts ? "eyeoff" : "eye"} size={20} /></button>
    <button class="icon-btn gear" aria-label={t("nav.settings")} onclick={() => (ui.view = "settings")}><Icon name="settings" size={20} /></button>
    <div class="seg period" role="group" aria-label={t("home.compare")}>
      {#each PERIODS as p}<button aria-pressed={period === p} onclick={() => pick(p)}>{t("cmpp." + p)}</button>{/each}
    </div>
  </header>

  {#if b}
    <div class="glance">
      <button class="gt" onclick={() => go("accounts")} style:--tone={toneColor(nw.change, Math.max(10000, Math.abs(nw.net) * 0.02))}>
        <span class="gl">{t("brief.netWorth")}</span>
        <span class="gv num" use:countUp={{ value: nw.net, format: whole }}></span>
        <span class="gd">{#if nw.change}<span class="ar">{nw.change > 0 ? "▲" : "▼"}</span> {money(Math.abs(nw.change), { cents: false })}{:else}{t("brief.flat")}{/if} <span class="faint">{t("brief.thisWeek")}</span></span>
      </button>
      <button class="gt" onclick={() => go("spending")} style:--tone={spendTone(sp)}>
        <span class="gl">{t("brief.spent")}</span>
        <span class="gv num" use:countUp={{ value: sp.now, format: whole }}></span>
        <span class="gd">{#if sp.diff}<span class="ar">{sp.diff > 0 ? "▲" : "▼"}</span> {sp.pct != null ? Math.abs(Math.round(sp.pct)) + "%" : money(Math.abs(sp.diff), { cents: false })}{:else}{t("brief.flat")}{/if} <span class="faint">{t("brief.vsShort")} {sp.then_label}</span></span>
      </button>
      {#if sp.pending.total > 0}
        <button class="gt" onclick={() => go("transactions")} style:--tone="var(--warn)">
          <span class="gl">{t("brief.pendingTitle")}</span>
          <span class="gv num" use:countUp={{ value: sp.pending.total, format: whole }}></span>
          <span class="gd"><span class="faint">{t("brief.projected", { amount: money(sp.pending.projected, { cents: false }) })}</span></span>
        </button>
      {/if}
      {#if nw.utilization != null}
        <button class="gt" onclick={() => go("accounts")} style:--tone={toneColor(30 - nw.utilization, 30)}>
          <span class="gl">{t("brief.cardUse")}</span>
          <span class="gv num" use:countUp={{ value: Math.round(nw.utilization), format: (v) => v + "%" }}></span>
          <span class="meter-g"><i style:width="{Math.min(100, nw.utilization)}%"></i><s></s></span>
        </button>
      {/if}
    </div>
  {:else}
    <div class="glance" aria-busy="true" aria-label={t("loading")}>
      {#each [0, 1, 2, 3] as k (k)}<div class="gt sk"><span class="skel" style="height:10px;width:50%"></span><span class="skel" style="height:22px;width:70%"></span><span class="skel" style="height:10px;width:40%"></span></div>{/each}
    </div>
  {/if}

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
                  <td class="num"><span class="chg" class:up={c.diff > 0} class:down={c.diff < 0} style:color={spendTone(c)} style:font-weight={c.pct != null ? toneWeight(c.pct, 60) : 600}>{signed(c.diff)}</span></td>
                </tr>
              {/each}
            </tbody>
            <tfoot><tr><td>{t("brief.total")}</td><td class="num">{money(sp.now, { cents: true })}</td><td class="num faint">{money(sp.then, { cents: true })}</td><td class="num"><span class="chg" class:up={sp.diff > 0} class:down={sp.diff < 0} style:color={spendTone(sp)}>{signed(sp.diff)}</span></td></tr></tfoot>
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
      {#if nw.by_type?.length}<div class="bytype" aria-label={t("nw.byType")}><TypeBar slices={nw.by_type} lens="type" showPct={false} /></div>{/if}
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
                  <span class="num wk"><span class="chg" class:up={a.change > 0} class:down={a.change < 0} style:color={acctTone(a)} style:font-weight={600}>{signed(a.change)}</span></span>
                </li>
              {/each}
            </ul>
            {#if g.accounts.length > 1}
              <p class="subtotal"><span class="grow">{t("brief.group." + g.id)}</span><span class="num">{money(g.value, { cents: true })}</span><span class="num wk"><span class="chg" class:up={g.change > 0} class:down={g.change < 0} style:color={acctTone(g)} style:font-weight={650}>{signed(g.change)}</span></span></p>
            {/if}
          </div>
        {/each}
      </div>
      {#if nw.utilization != null && nw.card_limit > 0}
        <p class="faint small">{t("brief.utilTotal", { pct: nw.utilization, limit: money(nw.card_limit, { cents: false }) })}</p>
      {/if}
    </section>

    <!-- Top moves from the account mix -->
    {#if topMoves.length}
      <section class="part moves" aria-labelledby="h-moves">
        <header class="ph"><p class="kicker" id="h-moves">{t("adv.top")}</p><button class="btn plain" onclick={() => go("advice")}>{t("adv.all")} <Icon name="chevron" size={12} /></button></header>
        <div class="recs">{#each topMoves as r (r.id)}<MixRec {r} />{/each}</div>
      </section>
    {/if}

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
  /* Very wide: the stories sit in two columns, each at a readable width; the header, glance and
     Ask span both. */
  :global(html[data-layout="verywide"] .content) > .brief { max-width: 1760px; grid-template-columns: repeat(2, minmax(0, 1fr)); align-items: start; }
  :global(html[data-layout="verywide"]) .brief > :global(:not(.part)) { grid-column: 1 / -1; }
  /* Short windows: the glance becomes one slim strip that scrolls sideways, so the stories keep
     the height. */
  :global(html:is([data-layout="short"], [data-h="tiny"])) .glance { display: flex; overflow-x: auto; gap: 8px; scrollbar-width: none; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .gt { flex: none; display: flex; align-items: baseline; gap: 8px; padding: 6px 12px 6px 14px; border-radius: 10px; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .gv { font-size: 17px; }
  :global(html:is([data-layout="short"], [data-h="tiny"])) .meter-g { width: 60px; margin: 0; align-self: center; }
  :global(html[data-h="tiny"]) .gd { display: none; }
  .brief > :global(*) { min-width: 0; }
  .brief > header { margin-bottom: 0; }
  .glance { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 12px; }
  .gt { all: unset; box-sizing: border-box; text-align: left; justify-items: start; cursor: pointer; display: grid; gap: 2px; padding: 14px 16px 14px 18px; border-radius: var(--radius); background: var(--card); border: 0.5px solid var(--line); box-shadow: var(--shadow); position: relative; overflow: hidden; }
  .gt::before { content: ""; position: absolute; inset: 0 auto 0 0; width: 4px; background: var(--tone, var(--line-strong)); }
  .gt::after { content: ""; position: absolute; inset: 0; background: linear-gradient(135deg, color-mix(in srgb, var(--tone, transparent) 10%, transparent), transparent 60%); pointer-events: none; }
  .gt:hover { border-color: var(--line-strong); transform: translateY(-1px); box-shadow: var(--lift); }
  .gt { transition: transform var(--t-fast) var(--ease-out), box-shadow var(--t-base), border-color var(--t-fast); animation: rise var(--t-slow) var(--ease-out) both; }
  .gt:nth-child(2) { animation-delay: 50ms; } .gt:nth-child(3) { animation-delay: 100ms; } .gt:nth-child(4) { animation-delay: 150ms; }
  .gt.sk { gap: 8px; cursor: default; }
  .brief > :global(.card) { animation: rise var(--t-slow) var(--ease-out) both; animation-delay: 120ms; }
  .gt:focus-visible { outline: 2px solid var(--accent); }
  .gl { font-size: 12px; font-weight: 600; color: var(--text-2); }
  .gv { font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  .gd { font-size: 12.5px; font-weight: 650; color: var(--tone, var(--text-2)); }
  .gd .faint { font-weight: 500; }
  .gd .ar { font-size: 10px; }
  .meter-g { position: relative; display: block; justify-self: stretch; width: 100%; height: 7px; border-radius: 4px; background: var(--track); margin-top: 6px; }
  .meter-g i { position: absolute; inset: 0 auto 0 0; border-radius: 4px; background: var(--tone); transform-origin: left; animation: grow 800ms var(--ease-out) both; transition: width var(--t-slow) var(--ease-out); }
  .meter-g s { position: absolute; left: 30%; top: -3px; bottom: -3px; width: 1.5px; background: var(--text-3); }
  .period button { padding: 4px 12px; white-space: nowrap; }
  .gear { display: none; }
  .small { font-size: 12px; }
  .part { padding: 22px 26px; }
  .bytype { margin: 4px 0 14px; }
  .moves { padding: 4px 0; }
  .moves .ph { padding: 0 4px; }
  .moves .recs { display: grid; gap: 10px; }
  .ph { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; margin-bottom: 8px; }
  .kicker { margin: 0; font-size: 12px; font-weight: 650; letter-spacing: .05em; text-transform: uppercase; color: var(--text-3); }
  .range { margin: 2px 0 0; color: var(--text-2); font-size: 13px; }
  .part :global(.lead) { font-size: 18px; line-height: 1.5; margin: 4px 0 12px; }
  .part :global(p) { line-height: 1.6; }
  .part :global(b) { font-weight: 650; }
  .stack { display: flex; gap: 2px; height: 26px; margin: 14px 0 4px; transform-origin: left; animation: grow 800ms var(--ease-out) both; }
  .seg.period { flex-wrap: wrap; max-width: 100%; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .seg.period { flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; justify-self: stretch; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .seg.period button { flex: none; }
  .seg-b { all: unset; flex-basis: 0; min-width: 3px; cursor: pointer; transition: flex-grow var(--t-slow) var(--ease-out), transform var(--t-fast), filter var(--t-fast); }
  .seg-b:hover { transform: scaleY(1.2); }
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
  .chg.up::before { content: "▲ "; font-size: 10px; }
  .chg.down::before { content: "▼ "; font-size: 10px; }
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
  :global(html:is([data-layout="phone"], [data-w="compact"])) .gear { display: inline-grid; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .period { flex-basis: 100%; overflow-x: auto; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .part { padding: 18px 16px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .part :global(.lead) { font-size: 16px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .wk { width: 92px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .glance { grid-template-columns: 1fr 1fr; gap: 10px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .gv { font-size: 20px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .meter { width: 80px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) th:nth-child(3), :global(html:is([data-layout="phone"], [data-w="compact"])) td:nth-child(3) { display: none; }
</style>
