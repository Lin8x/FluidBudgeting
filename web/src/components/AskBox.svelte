<script lang="ts">
  // Ask a plain question about your money. Answered by the core from data on this device;
  // nothing leaves it.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, type View } from "../lib/state.svelte";
  import Icon from "./Icon.svelte";
  import Md from "./Md.svelte";

  let { suggestions = [] }: { suggestions?: string[] } = $props();
  let q = $state("");
  let thread = $state<any[]>([]);
  let busy = $state(false);
  let input: HTMLInputElement;

  async function ask(text: string) {
    const question = text.trim();
    if (!question || busy) return;
    busy = true;
    try {
      const a = await call("ask", { q: question });
      thread = [...thread.slice(-3), a];
      q = "";
    } finally {
      busy = false;
    }
  }
  function open(o: any) {
    if (!o?.view) return;
    if (o.category) ui.txnCategory = o.category;
    if (o.to) ui.moveTo = o.to;
    ui.view = o.view as View;
  }
</script>

<section class="card ask" aria-label={t("ask.title")}>
  <form class="askbar" onsubmit={(e) => { e.preventDefault(); ask(q); }}>
    <Icon name="ask" size={20} />
    <input bind:this={input} bind:value={q} placeholder={t("ask.placeholder")} aria-label={t("ask.placeholder")} autocomplete="off" enterkeyhint="send" />
    <button class="primary" type="submit" disabled={!q.trim() || busy}>{t("ask.go")}</button>
  </form>

  {#each thread as a, i (i + a.question)}
    <article class="answer" aria-live="polite">
      <header>
        <p class="q">{a.question}</p>
        {#if i === thread.length - 1}<button class="icon-btn" aria-label={t("close")} onclick={() => (thread = [])}><Icon name="close" size={16} /></button>{/if}
      </header>
      <Md text={a.answer} cls="a" />
      {#if a.table?.rows?.length}
        <div class="tbl">
          <table>
            <thead><tr>{#each a.table.columns as c, j}<th class:num={j > 0}>{c}</th>{/each}</tr></thead>
            <tbody>
              {#each a.table.rows as r}<tr>{#each r as c, j}<td class:num={j > 0} class:up={j === r.length - 1 && typeof c === "string" && c.startsWith("+")} class:down={j === r.length - 1 && typeof c === "string" && c.startsWith("−")}>{ui.hideAmounts && j > 0 && /\$/.test(c) ? "•••••" : c}</td>{/each}</tr>{/each}
            </tbody>
          </table>
        </div>
      {/if}
      {#if a.items?.length}
        <ul class="items">
          {#each a.items as x}
            <li><span class="grow"><b>{x.name ?? x.vendor}</b><span class="faint">&nbsp;· {x.when}{#if x.pending} · {t("brief.pending")}{/if}</span></span><span class="num">{money(x.amount, { cents: true })}</span></li>
          {/each}
        </ul>
      {/if}
      {#if i === thread.length - 1}
        <div class="chips">
          {#if a.open?.view}<button class="chip link" onclick={() => open(a.open)}>{t("ask.open")} <Icon name="chevron" size={12} /></button>{/if}
          {#each a.followups ?? [] as f}<button class="chip" onclick={() => ask(f)}>{f}</button>{/each}
        </div>
      {/if}
    </article>
  {/each}

  {#if !thread.length && suggestions.length}
    <div class="chips">{#each suggestions.slice(0, 5) as s}<button class="chip" onclick={() => ask(s)}>{s}</button>{/each}</div>
  {/if}
</section>

<style>
  .ask { padding: 14px 16px; }
  .askbar { display: flex; align-items: center; gap: 10px; color: var(--text-3); }
  .askbar input { flex: 1; border: 0; background: transparent; font-size: 16px; padding: 8px 0; color: var(--text); outline: none; min-width: 0; }
  .askbar button { flex: none; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .chip { border: 0.5px solid var(--line-strong); background: var(--card-2); color: var(--text); border-radius: 999px; padding: 6px 12px; font-size: 13px; cursor: pointer; }
  .chip:hover { background: var(--accent-soft); }
  .chip.link { color: var(--accent); display: inline-flex; align-items: center; gap: 4px; }
  .answer { border-top: 0.5px solid var(--line); margin-top: 12px; padding-top: 12px; }
  .answer header { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .q { margin: 0; font-weight: 600; color: var(--text-2); }
  .answer :global(.a) { margin: 6px 0 0; line-height: 1.6; font-size: 15px; }
  .tbl { overflow-x: auto; margin-top: 10px; }
  table { width: 100%; border-collapse: collapse; font-size: 14px; }
  th { text-align: left; font-weight: 600; color: var(--text-3); font-size: 12px; padding: 6px 8px; border-bottom: 0.5px solid var(--line-strong); white-space: nowrap; }
  td { padding: 7px 8px; border-bottom: 0.5px solid var(--line); }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  td.up::before { content: "▲ "; color: var(--series-2); font-size: 10px; }
  td.down::before { content: "▼ "; color: var(--series-1); font-size: 10px; }
  .items { list-style: none; padding: 0; margin: 10px 0 0; }
  .items li { display: flex; gap: 10px; padding: 6px 0; border-bottom: 0.5px solid var(--line); font-size: 14px; }
  .grow { flex: 1; min-width: 0; }
</style>
