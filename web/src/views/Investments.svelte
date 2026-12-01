<script lang="ts">
  import { call } from "../lib/core";
  import { money, pct, ago } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { refreshPrices } from "../lib/automation";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";
  import BarList from "../components/BarList.svelte";

  let holdings = $state<any[]>([]);
  let accounts = $state<any[]>([]);
  let open = $state(false);
  let draft = $state<any>({});
  let busy = $state(false);
  const CLASSES = ["stock", "etf", "fund", "crypto", "bond", "cash"];

  $effect(() => {
    ui.rev;
    call("list", { kind: "holding" }).then((h) => (holdings = h));
    call("list", { kind: "account" }).then((a) => (accounts = a.filter((x: any) => ["investment", "retirement", "crypto"].includes(x.kind))));
  });

  const val = (h: any) => Math.round(h.quantity * h.price * 100);
  const total = $derived(holdings.reduce((s, h) => s + val(h), 0));
  const cost = $derived(holdings.reduce((s, h) => s + (h.cost_basis ?? 0), 0));
  const byClass = $derived(
    CLASSES.map((c) => ({ id: c, name: t("class." + c), amount: holdings.filter((h) => (h.class || "stock") === c).reduce((s, h) => s + val(h), 0) })).filter((x) => x.amount > 0).sort((a, b) => b.amount - a.amount),
  );

  async function refreshNow() {
    busy = true;
    try {
      const n = await refreshPrices();
      toast(t("pricesUpdated", { n }));
      refresh();
    } catch (e: any) {
      toast(e.message, "error");
    } finally {
      busy = false;
    }
  }
  function edit(h?: any) {
    draft = h ? { ...h, cost_basis: ((h.cost_basis ?? 0) / 100).toFixed(2) } : { account: accounts[0]?.id ?? "", symbol: "", name: "", quantity: "", price: "", class: "etf", cost_basis: "" };
    open = true;
  }
  async function save(e: Event) {
    e.preventDefault();
    let acc = draft.account;
    if (!acc) acc = (await call<{ id: string }>("put", { kind: "account", value: { name: t("brokerage"), kind: "investment", currency: ui.currency, source: "prices" } })).id;
    await call("put", { kind: "holding", value: { ...draft, account: acc, symbol: String(draft.symbol).toUpperCase().trim(), quantity: Number(draft.quantity), price: Number(draft.price) || 0, cost_basis: Math.round(parseFloat(draft.cost_basis || "0") * 100) } });
    open = false;
    refresh();
    if (!draft.price) refreshNow();
  }
  async function remove() {
    await call("delete", { kind: "holding", id: draft.id });
    open = false;
    refresh();
  }
</script>

<header class="vh">
  <h1>{t("nav.investments")}</h1>
  {#if ui.settings.prices_at}<span class="faint">{t("pricesAgo", { when: ago(ui.settings.prices_at) })}</span>{/if}
  <button class="btn" onclick={refreshNow} disabled={busy}><Icon name="sync" />{t("refreshPrices")}</button>
  <button class="btn primary" onclick={() => edit()}><Icon name="plus" />{t("addHolding")}</button>
</header>

<div class="grid cols-3 kpis">
  <div class="card kpi"><span class="label">{t("marketValue")}</span><span class="value num">{money(total)}</span></div>
  <div class="card kpi"><span class="label">{t("costBasis")}</span><span class="value num">{money(cost)}</span></div>
  <div class="card kpi"><span class="label">{t("gain")}</span><span class="value num {total - cost >= 0 ? 'good' : 'bad'}">{money(total - cost, { sign: true })} {#if cost}<small>({pct((total - cost) / cost)})</small>{/if}</span></div>
</div>

<div class="grid cols-3">
  <section class="card span2 flush">
    {#if holdings.length}
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("symbol")}</th><th>{t("name")}</th><th class="r">{t("shares")}</th><th class="r">{t("price")}</th><th class="r">{t("value")}</th><th class="r">{t("gain")}</th></tr></thead>
        <tbody>
          {#each [...holdings].sort((a, b) => val(b) - val(a)) as h (h.id)}
            {@const g = val(h) - (h.cost_basis ?? 0)}
            <tr class="click" onclick={() => edit(h)} tabindex="0" onkeydown={(e) => e.key === "Enter" && edit(h)}>
              <td><strong>{h.symbol || "—"}</strong></td><td class="muted">{h.name}</td>
              <td class="r">{ui.hideAmounts ? "•••" : h.quantity}</td><td class="r">{money(Math.round(h.price * 100), { cents: true })}</td>
              <td class="r"><strong>{money(val(h))}</strong></td><td class="r {g >= 0 ? 'good' : 'bad'}">{h.cost_basis ? money(g, { sign: true }) : "—"}</td>
            </tr>
          {/each}
        </tbody>
      </table></div>
    {:else}
      <div class="empty"><p>{t("noHoldings")}</p><button class="btn primary" onclick={() => edit()}>{t("addHolding")}</button></div>
    {/if}
  </section>
  <section class="card" aria-labelledby="alloc">
    <header><h3 id="alloc">{t("allocation")}</h3></header>
    {#if byClass.length}<BarList items={byClass} {total} />{:else}<p class="empty">—</p>{/if}
    <p class="faint small">{t("pricesPrivacy")}</p>
  </section>
</div>

<Sheet bind:open title={draft.id ? draft.symbol : t("addHolding")}>
  <form onsubmit={save} class="stack">
    <div class="grid cols-2">
      <label class="field"><span>{t("symbol")}</span><input type="text" bind:value={draft.symbol} placeholder="VTI" autocapitalize="characters" /></label>
      <label class="field"><span>{t("type")}</span><select bind:value={draft.class}>{#each CLASSES as c}<option value={c}>{t("class." + c)}</option>{/each}</select></label>
    </div>
    <label class="field"><span>{t("name")}</span><input type="text" bind:value={draft.name} /></label>
    <div class="grid cols-2">
      <label class="field"><span>{t("shares")}</span><input type="number" step="any" bind:value={draft.quantity} required /></label>
      <label class="field"><span>{t("priceAuto")}</span><input type="number" step="any" bind:value={draft.price} /></label>
    </div>
    <div class="grid cols-2">
      <label class="field"><span>{t("costBasis")}</span><input type="number" step="any" bind:value={draft.cost_basis} /></label>
      <label class="field"><span>{t("account")}</span><select bind:value={draft.account}><option value="">{t("newBrokerage")}</option>{#each accounts as a}<option value={a.id}>{a.name}</option>{/each}</select></label>
    </div>
    <footer>{#if draft.id}<button type="button" class="btn danger" onclick={remove}>{t("delete")}</button><span class="spacer"></span>{/if}
      <button type="button" class="btn" onclick={() => (open = false)}>{t("cancel")}</button><button class="btn primary">{t("save")}</button></footer>
  </form>
</Sheet>

<style>
  .kpis { margin-bottom: 14px; }
  .span2 { grid-column: span 2; }
  @media (max-width: 760px) { .span2 { grid-column: auto; } }
  .flush { padding: 4px 8px; overflow-x: auto; }
  .small { font-size: 11.5px; margin-top: 12px; }
  small { font-size: 12px; font-weight: 500; }
</style>
