<script lang="ts">
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";

  let month = $state(new Date().toISOString().slice(0, 7));
  let list = $state<any[]>([]);
  let cats = $state<any[]>([]);
  let open = $state(false);
  let draft = $state({ id: "", category: "", amount: "", rollover: false });

  $effect(() => {
    ui.rev;
    call("budgets", { month }).then((b) => (list = b));
    call("list", { kind: "category" }).then((c) => (cats = c.filter((x: any) => !x.income && !x.excluded).sort((a: any, b: any) => a.name.localeCompare(b.name))));
  });

  const total = $derived(list.reduce((s, b) => s + b.limit + b.carried, 0));
  const spent = $derived(list.reduce((s, b) => s + b.spent, 0));

  function edit(b?: any) {
    draft = b ? { id: b.id, category: b.category, amount: String((b.limit / 100).toFixed(0)), rollover: false } : { id: "", category: cats[0]?.id ?? "", amount: "", rollover: false };
    if (b) call("list", { kind: "budget" }).then((all) => (draft.rollover = !!all.find((x: any) => x.id === b.id)?.rollover));
    open = true;
  }
  async function save(e: Event) {
    e.preventDefault();
    await call("put", { kind: "budget", value: { id: draft.id || undefined, category: draft.category, amount: Math.round(parseFloat(draft.amount) * 100), rollover: draft.rollover } });
    open = false;
    refresh();
  }
  async function remove() {
    await call("delete", { kind: "budget", id: draft.id });
    open = false;
    refresh();
  }
  function shift(n: number) {
    const d = new Date(month + "-15T12:00");
    d.setMonth(d.getMonth() + n);
    month = d.toISOString().slice(0, 7);
  }
  async function applyStd() {
    const r = await call<{ added: number }>("apply_standards");
    toast(r.added ? t("feat.applied", { n: r.added }) : t("feat.appliedNone"));
    refresh();
  }
</script>

<header class="vh">
  <h1>{t("nav.budgets")}</h1>
  <button class="icon-btn" onclick={() => shift(-1)} aria-label={t("prevMonth")}><Icon name="back" /></button>
  <strong>{new Date(month + "-15T12:00").toLocaleDateString(undefined, { month: "long", year: "numeric" })}</strong>
  <button class="icon-btn" onclick={() => shift(1)} aria-label={t("nextMonth")}><Icon name="chevron" /></button>
  {#if ui.settings.features?.standards !== false}<button class="btn" onclick={applyStd} title={t("feat.applyStdHelp")}><Icon name="target" />{t("bud.applyStd")}</button>{/if}
  <button class="btn primary" onclick={() => edit()}><Icon name="plus" />{t("addBudget")}</button>
</header>

<section class="card summary">
  <div class="row"><div class="kpi"><span class="label">{t("budgeted")}</span><span class="value num">{money(total)}</span></div>
    <div class="kpi"><span class="label">{t("spent")}</span><span class="value num">{money(spent)}</span></div>
    <div class="kpi"><span class="label">{t("left")}</span><span class="value num {total - spent < 0 ? 'bad' : 'good'}">{money(total - spent)}</span></div></div>
</section>

{#if list.length}
  <div class="grid cols-3">
    {#each list as b (b.id)}
      {@const lim = b.limit + b.carried}
      <button class="card budget" onclick={() => edit(b)}>
        <div class="row"><span class="dot" style:background={b.color}></span><strong>{b.name}</strong><span class="spacer"></span>
          {#if b.over}<span class="chip bad">{t("over")}</span>{:else if b.spent > b.pace}<span class="chip">{t("aheadOfPace")}</span>{/if}</div>
        <div class="num big">{money(b.remaining)} <span class="faint">{t("leftOf", { total: money(lim) })}</span></div>
        <div class="bar track" title={t("paceMarker")}><i style:width="{Math.min(100, (b.spent / Math.max(lim, 1)) * 100)}%" style:background={b.over ? "var(--bad)" : undefined}></i><b style:left="{Math.min(100, (b.pace / Math.max(lim, 1)) * 100)}%"></b></div>
        {#if b.carried}<div class="faint small">{t("carried", { amount: money(b.carried, { sign: true }) })}</div>{/if}
      </button>
    {/each}
  </div>
{:else}
  <div class="empty card"><EmptyArt kind="cards" /><p>{t("noBudgets")}</p><button class="btn primary" onclick={() => edit()}>{t("addBudget")}</button></div>
{/if}

<Sheet bind:open title={draft.id ? t("editBudget") : t("addBudget")}>
  <form onsubmit={save} class="stack">
    <label class="field"><span>{t("category")}</span><select bind:value={draft.category}>{#each cats as c}<option value={c.id}>{c.name}</option>{/each}</select></label>
    <label class="field"><span>{t("monthlyLimit")}</span><input type="number" min="1" step="1" bind:value={draft.amount} required /></label>
    <label class="row"><input class="switch" type="checkbox" bind:checked={draft.rollover} /> {t("rollover")}</label>
    <footer>{#if draft.id}<button type="button" class="btn danger" onclick={remove}>{t("delete")}</button><span class="spacer"></span>{/if}
      <button type="button" class="btn" onclick={() => (open = false)}>{t("cancel")}</button><button class="btn primary">{t("save")}</button></footer>
  </form>
</Sheet>

<style>
  .summary { margin-bottom: 14px; }
  .summary .row { gap: 36px; }
  .budget { all: unset; display: grid; gap: 10px; background: var(--card); border-radius: var(--radius); border: 0.5px solid var(--line); box-shadow: var(--shadow); padding: 16px; cursor: default; }
  .budget:focus-visible { outline: 2px solid var(--accent); }
  .big { font-size: 18px; font-weight: 650; }
  .big .faint { font-size: 12px; font-weight: 500; }
  .track { position: relative; height: 8px; overflow: visible; }
  .track b { position: absolute; top: -3px; width: 2px; height: 14px; background: var(--text-3); border-radius: 1px; }
  .small { font-size: 11.5px; }
</style>
