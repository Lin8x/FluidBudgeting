<script lang="ts">
  // What changed, by category: a diverging bar per category (up = warm, down = cool, around a
  // neutral center line). Click a row to see where the money went and what to do about it.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import Icon from "./Icon.svelte";
  import Delta from "./Delta.svelte";

  let { cmp, budgets = [], tips = [], limit = 6 }: { cmp: any; budgets?: any[]; tips?: any[]; limit?: number } = $props();
  let open = $state<string | null>(null);
  let all = $state(false);
  let detail = $state<Record<string, any[]>>({});

  const rows = $derived(cmp.categories.filter((c: any) => c.change.now || c.change.then));
  const shown = $derived(all ? rows : rows.slice(0, limit));
  const maxAbs = $derived(Math.max(1, ...rows.map((c: any) => Math.abs(c.change.diff))));
  const days = (a: string, b: string) => (new Date(b + "T12:00").getTime() - new Date(a + "T12:00").getTime()) / 864e5 + 1;
  const monthly = (amount: number) => Math.round((amount / Math.max(1, days(cmp.then.from, cmp.then.to))) * 30.4);

  async function toggle(id: string) {
    open = open === id ? null : id;
    if (open && !detail[id]) {
      const s = await call("spending", { from: cmp.now.from, to: cmp.now.to, top: 200 });
      detail = { ...detail, [id]: s.by_vendor.filter((v: any) => v.category === id).slice(0, 4) };
    }
  }
  async function setBudget(category: string, amount: number) {
    const rounded = Math.max(1000, Math.round(amount / 1000) * 1000);
    await call("put", { kind: "budget", value: { category, amount: rounded, rollover: false } });
    toast(t("chg.budgetSet", { amount: money(rounded, { cents: false }) }));
    refresh();
  }
  function seeTxns(category: string) {
    ui.txnCategory = category;
    ui.view = "transactions";
  }
</script>

<ul class="chg">
  {#each shown as c (c.category)}
    {@const up = c.change.diff > 0}
    {@const w = (Math.abs(c.change.diff) / maxAbs) * 50}
    {@const b = budgets.find((x: any) => x.category === c.category)}
    {@const tip = tips.find((x: any) => x.category === c.category)}
    <li class:open={open === c.category}>
      <button class="head" aria-expanded={open === c.category} onclick={() => toggle(c.category)}>
        <span class="dot" style:background={c.color}></span>
        <span class="name">{c.name}</span>
        <span class="div" aria-hidden="true">
          <i class="mid"></i>
          {#if c.change.diff}<i class="b {up ? 'up' : 'down'}" style:width="{Math.max(1.5, w)}%" style:left={up ? "50%" : `${50 - Math.max(1.5, w)}%`}></i>{/if}
        </span>
        <span class="num amt">{money(c.change.now, { cents: false })}</span>
        <Delta change={c.change} goodWhenDown />
        <Icon name="chevron" size={14} />
      </button>
      {#if open === c.category}
        <div class="more">
          <p>{c.change.then ? t(up ? "chg.sentenceUp" : c.change.diff < 0 ? "chg.sentenceDown" : "chg.sentenceSame", { name: c.name, now: money(c.change.now, { cents: false }), then: money(c.change.then, { cents: false }), diff: money(Math.abs(c.change.diff), { cents: false }) }) : t("chg.sentenceNew", { name: c.name, now: money(c.change.now, { cents: false }) })}</p>
          {#if detail[c.category]?.length}
            <div class="where">
              <span class="faint small">{t("chg.where")}</span>
              {#each detail[c.category] as v}<span class="pill">{v.name} <b class="num">{money(v.amount, { cents: false })}</b></span>{/each}
            </div>
          {/if}
          {#if tip}<p class="idea"><Icon name="sparkle" size={14} /> <span><b>{tip.title}.</b> {tip.detail}</span></p>{/if}
          <div class="row wrap actions">
            {#if b}
              <span class="faint small">{t("chg.hasBudget", { amount: money(b.limit + b.carried, { cents: false }), left: money(b.remaining, { cents: false }) })}</span>
              <button class="btn" onclick={() => (ui.view = "budgets")}>{t("chg.editBudget")}</button>
            {:else if c.change.then > 0 && up}
              <button class="btn primary" onclick={() => setBudget(c.category, monthly(c.change.then))}>{t("chg.capAt", { amount: money(Math.max(1000, Math.round(monthly(c.change.then) / 1000) * 1000), { cents: false }) })}</button>
            {:else if !b}
              <button class="btn" onclick={() => setBudget(c.category, monthly(Math.max(c.change.now, c.change.then)))}>{t("chg.addBudget")}</button>
            {/if}
            <button class="btn plain" onclick={() => seeTxns(c.category)}>{t("chg.seeTxns")}</button>
          </div>
        </div>
      {/if}
    </li>
  {/each}
</ul>
{#if rows.length > limit}
  <button class="btn plain showall" onclick={() => (all = !all)}>{all ? t("showLess") : t("showMore", { n: rows.length - limit })}</button>
{/if}

<style>
  .chg { list-style: none; margin: 0; padding: 0; }
  .chg > li { border-bottom: 0.5px solid var(--line); }
  .chg > li:last-child { border-bottom: 0; }
  .head { all: unset; box-sizing: border-box; display: grid; grid-template-columns: 10px minmax(80px, 1.1fr) minmax(60px, 1fr) 70px 120px 14px; align-items: center; gap: 10px; width: 100%; padding: 11px 4px; cursor: default; border-radius: 8px; }
  .head:hover { background: var(--card-2); }
  .head:focus-visible { outline: 2px solid var(--accent); }
  .head :global(svg) { color: var(--text-3); transition: transform .15s; }
  li.open .head :global(svg) { transform: rotate(90deg); }
  .head :global(.delta) { justify-self: end; }
  .dot { width: 10px; height: 10px; border-radius: 3px; }
  .name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-weight: 520; }
  .div { position: relative; height: 10px; }
  .div .mid { position: absolute; left: 50%; top: -3px; bottom: -3px; width: 1px; background: var(--line-strong); }
  .div .b { position: absolute; top: 1px; height: 8px; border-radius: 4px; }
  .b.up { background: var(--series-2); }
  .b.down { background: var(--series-1); }
  .amt { text-align: right; font-weight: 600; }
  .more { padding: 2px 4px 14px 24px; display: grid; gap: 10px; }
  .more p { margin: 0; color: var(--text-2); }
  .where { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .pill { background: var(--card-2); border: 0.5px solid var(--line); border-radius: 99px; padding: 2px 10px; font-size: 12.5px; }
  .idea { display: flex; gap: 8px; align-items: flex-start; background: var(--accent-soft); color: var(--text) !important; padding: 10px 12px; border-radius: 10px; font-size: 13px; }
  .idea :global(svg) { color: var(--accent); flex: none; margin-top: 2px; }
  .small { font-size: 12px; }
  .actions { gap: 8px; }
  .showall { margin-top: 6px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .head { grid-template-columns: 10px 1fr 64px 104px 14px; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .div { display: none; }
</style>
