<script lang="ts">
  // Automate a budget split: pick 50/30/20 (or another split), see what moves where each
  // payday, and follow step-by-step guides for your bank, app or payroll system.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import { toneColor } from "../lib/tone";
  import Md from "../components/Md.svelte";
  import Icon from "../components/Icon.svelte";

  let p = $state<any>(null);
  let freq = $state("");
  let incomeText = $state("");
  let custom = $state<{ needs: number; wants: number; save: number } | null>(null);
  let bank = $state(localStorage.getItem("fb.transferBank") ?? "");

  function args() {
    const a: any = {};
    if (freq) a.freq = freq;
    const inc = Math.round(parseFloat(incomeText.replace(/[^0-9.]/g, "") || "0") * 100);
    if (inc > 0) a.income = inc;
    if (custom) Object.assign(a, custom);
    return a;
  }
  $effect(() => {
    ui.rev;
    call("transfers", args()).then((r) => {
      p = r;
      if (!bank) bank = r.bank || "other";
    });
  });

  async function saveSplit(s: { needs: number; wants: number; save: number }) {
    custom = null;
    await call("set_setting", { key: "split", value: s });
    refresh();
  }
  async function setFreq(id: string) {
    freq = id;
    await call("set_setting", { key: "pay_freq", value: id });
    refresh();
  }
  function pickBank(id: string) {
    bank = id;
    localStorage.setItem("fb.transferBank", id);
    call("set_setting", { key: "transfer_bank", value: id });
  }
  async function toggleDone(id: string) {
    const done: string[] = p.done ?? [];
    await call("set_setting", { key: "transfers_done", value: done.includes(id) ? done.filter((x) => x !== id) : [...done, id] });
    refresh();
  }
  async function makeBudgets() {
    const r = await call("apply_standards");
    toast(r.added ? t("xfer.budgetsMade", { n: r.added }) : t("xfer.budgetsNone"));
    refresh();
  }
  const customSum = $derived(custom ? custom.needs + custom.wants + custom.save : 100);
  const guide = $derived(p?.guides.find((g: any) => g.id === bank));
  const COLORS: Record<string, string> = { needs: "var(--series-1)", wants: "var(--series-2)", save: "var(--good)" };
  const KINDS = ["payroll", "bank", "app"];
</script>

<header class="vh"><h1>{t("nav.transfers")}</h1></header>

{#if p}
  <section class="card">
    <p class="intro">{t("xfer.intro")}</p>
    <div class="presets">
      {#each p.presets as s (s.id)}
        {@const on = !custom && p.split.needs === s.needs && p.split.wants === s.wants && p.split.save === s.save}
        <button class="preset" aria-pressed={on} onclick={() => saveSplit({ needs: s.needs, wants: s.wants, save: s.save })}>
          <b>{s.name}</b><span>{s.about}</span>
        </button>
      {/each}
      <button class="preset" aria-pressed={!!custom} onclick={() => (custom = { ...p.split })}><b>{t("xfer.custom")}</b><span>{t("xfer.customHelp")}</span></button>
    </div>
    {#if custom}
      <div class="row wrap custom">
        {#each ["needs", "wants", "save"] as k}
          <label class="field"><span>{t("xfer." + k)} %</span><input type="number" min="0" max="100" bind:value={custom[k as "needs"]} /></label>
        {/each}
        <button class="btn primary" disabled={customSum !== 100} onclick={() => saveSplit(custom!)}>{t("save")}</button>
        {#if customSum !== 100}<span class="bad small">{t("xfer.sum", { n: customSum })}</span>{/if}
      </div>
    {/if}
    <div class="row wrap ctl">
      <label class="field"><span>{t("xfer.freq")}</span>
        <select value={p.freq} onchange={(e) => setFreq((e.currentTarget as HTMLSelectElement).value)}>{#each p.freqs as f}<option value={f.id}>{f.name}</option>{/each}</select>
      </label>
      <label class="field"><span>{t("xfer.income")}</span>
        <input type="text" inputmode="decimal" placeholder={p.income ? money(p.income, { cents: false }) : t("xfer.incomeHint")} bind:value={incomeText} />
      </label>
    </div>
    <p class="faint small">{t("xfer.src." + p.income_source)}</p>
  </section>

  {#if p.income > 0}
    <div class="stack-bar" role="img" aria-label={p.buckets.map((b: any) => `${t("xfer." + b.id)} ${b.pct}%`).join(", ")}>
      {#each p.buckets as b (b.id)}{#if b.pct}<i style:flex-grow={b.pct} style:background={COLORS[b.id]}></i>{/if}{/each}
    </div>
    <div class="grid cols-3 buckets">
      {#each p.buckets as b (b.id)}
        <section class="card bucket" style:--c={COLORS[b.id]}>
          <span class="gl">{t("xfer." + b.id)} · {b.pct}%</span>
          <b class="num big">{money(b.per_pay, { cents: false })}<small>{t("xfer.perPay")}</small></b>
          <span class="faint small">{t("xfer.perMonth", { amount: money(b.monthly, { cents: false }) })}</span>
          {#if p.now}
            {@const diff = p.now[b.id] - b.pct}
            <span class="small">{t("xfer.now", { pct: p.now[b.id] })}
              <span style:color={toneColor(b.id === "save" ? diff : -diff, 15)}>({diff > 0 ? "+" : ""}{diff} {t("pf.pts")})</span></span>
          {/if}
          <p class="small muted">{b.where}</p>
        </section>
      {/each}
    </div>

    <div class="grid cols-2">
      <section class="card">
        <header><h3>{t("xfer.setUp")}</h3></header>
        <ul class="todo">
          {#each p.transfers as x (x.id)}
            <li><label><input type="checkbox" checked={p.done.includes(x.id)} onchange={() => toggleDone(x.id)} /><Md text={x.text} tag="span" cls={p.done.includes(x.id) ? "struck" : ""} /></label></li>
          {/each}
        </ul>
        <button class="btn" onclick={makeBudgets}><Icon name="budgets" />{t("xfer.makeBudgets")}</button>
      </section>

      <section class="card">
        <header><h3>{t("xfer.guide")}</h3></header>
        <label class="field"><span>{t("xfer.where")}</span>
          <select value={bank} onchange={(e) => pickBank((e.currentTarget as HTMLSelectElement).value)}>
            {#each KINDS as k}
              <optgroup label={t("xfer.kind." + k)}>{#each p.guides.filter((g: any) => g.kind === k) as g (g.id)}<option value={g.id}>{g.name}</option>{/each}</optgroup>
            {/each}
          </select>
        </label>
        {#if guide}
          {#if guide.tip}<p class="tip small"><Icon name="info" size={14} /> {guide.tip}</p>{/if}
          <ol class="gsteps">{#each guide.steps as s}<li><Md text={s} tag="span" /></li>{/each}</ol>
          {#if guide.url}<button class="btn plain" onclick={() => openExternal(guide.url)}><Icon name="open" />{t("xfer.open", { name: guide.name })}</button>{/if}
          <p class="faint small">{p.note}</p>
        {/if}
      </section>
    </div>
  {:else}
    <section class="card empty"><p>{t("xfer.noIncome")}</p></section>
  {/if}
{/if}

<style>
  .intro { margin: 0 0 12px; color: var(--text-2); }
  .presets { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 8px; }
  .preset { display: grid; gap: 2px; text-align: left; padding: 10px 12px; border-radius: 10px; border: 0.5px solid var(--line); background: var(--bg); color: var(--text); cursor: pointer; }
  .preset span { font-size: 12px; color: var(--text-2); line-height: 1.35; }
  .preset[aria-pressed="true"] { border-color: var(--accent); box-shadow: 0 0 0 1.5px var(--accent) inset; background: var(--accent-soft); }
  .custom { margin-top: 10px; align-items: end; gap: 8px; }
  .custom .field { width: 90px; }
  .ctl { margin: 12px 0 4px; gap: 12px; }
  .ctl .field { display: grid; gap: 4px; flex: 1 1 160px; }
  .small { font-size: 12.5px; }
  p { margin: 0; }
  .stack-bar { display: flex; gap: 2px; height: 12px; margin: 16px 0 12px; }
  .stack-bar i { flex-basis: 0; border-radius: 3px; }
  .buckets { margin-bottom: 16px; }
  .bucket { display: grid; gap: 4px; border-top: 3px solid var(--c); }
  .gl { font-size: 12.5px; color: var(--text-2); font-weight: 550; }
  .big { font-size: 24px; }
  .big small { font-size: 12px; font-weight: 500; color: var(--text-2); margin-left: 4px; }
  .todo { list-style: none; padding: 0; margin: 0 0 12px; display: grid; gap: 10px; }
  .todo label { display: grid; grid-template-columns: 20px 1fr; gap: 8px; align-items: start; line-height: 1.45; cursor: pointer; }
  .todo input { margin-top: 3px; }
  :global(.struck) { text-decoration: line-through; color: var(--text-3); }
  .field { display: grid; gap: 4px; }
  .tip { display: flex; gap: 6px; align-items: flex-start; margin: 10px 0 0; padding: 8px 10px; border-radius: 8px; background: var(--accent-soft); }
  .gsteps { margin: 12px 0 8px; padding-left: 20px; display: grid; gap: 8px; line-height: 1.45; }
  .empty { color: var(--text-2); margin-top: 16px; }
</style>
