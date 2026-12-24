<script lang="ts">
  import { call } from "../lib/core";
  import { money, day, today } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { pickFile } from "../lib/platform";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";
  import { layout } from "../lib/layout.svelte";

  let q = $state("");
  let account = $state("");
  let category = $state(ui.txnCategory);
  ui.txnCategory = "";
  let data = $state<{ total: number; items: any[] }>({ total: 0, items: [] });
  let cats = $state<any[]>([]);
  let accounts = $state<any[]>([]);
  let limit = $state(150);
  let onlyRandom = $state(false);
  let editing = $state<any>(null);
  let scope = $state<"one" | "vendor">("vendor");
  let adding = $state(false);
  let importing = $state(false);
  let draft = $state({ date: today(), payee: "", amount: "", account: "", memo: "" });
  let imp = $state({ account: "", day_first: false, negate: false, text: "", name: "" });
  let search: HTMLInputElement;
  // Other purchases from the same vendor, shown beside or under the editor.
  let history = $state<any[]>([]);
  $effect(() => {
    ui.rev;
    const v = editing?.vendor;
    if (!v) return void (history = []);
    call<{ items: any[] }>("txns", { vendor: v, limit: 9 }).then((r) => (history = r.items.filter((x) => x.id !== editing?.id).slice(0, 8)));
  });
  // Where the editor lives depends on the room: beside the list from two panes, a sheet in one.
  // The selection is kept when the window changes, so it moves between the two.
  const side = $derived(layout.panes > 1);

  $effect(() => {
    ui.rev;
    call("txns", { q, account, category, limit, random: onlyRandom }).then((r) => (data = r));
  });
  $effect(() => {
    ui.rev;
    call("list", { kind: "category" }).then((c) => (cats = c.sort((a: any, b: any) => a.name.localeCompare(b.name))));
    call("list", { kind: "account" }).then((a) => (accounts = a));
  });

  const catName = (id: string) => cats.find((c) => c.id === id)?.name ?? id;
  const accName = (id: string) => accounts.find((a) => a.id === id)?.name ?? "";

  async function saveCategory(cat: string) {
    if (scope === "vendor") await call("move_vendor", { vendor: editing.vendor, category: cat });
    else await call("set_txn_category", { id: editing.id, category: cat });
    toast(scope === "vendor" ? t("movedVendor", { vendor: editing.vendor_name, category: catName(cat) }) : t("saved"));
    editing = null;
    refresh();
  }

  async function add(e: Event) {
    e.preventDefault();
    const amount = Math.round(parseFloat(draft.amount.replace(/[^0-9.-]/g, "")) * 100);
    if (!draft.payee || !amount || !draft.account) return toast(t("fillAll"), "error");
    await call("put", { kind: "txn", value: { date: draft.date, payee: draft.payee, amount: -Math.abs(amount) * (draft.amount.trim().startsWith("+") ? -1 : 1), account: draft.account, memo: draft.memo, external_id: "manual:" + crypto.randomUUID() } });
    adding = false;
    draft = { date: today(), payee: "", amount: "", account: draft.account, memo: "" };
    refresh();
  }

  async function choose() {
    const f = await pickFile(".csv,.ofx,.qfx,.qif,.txt");
    if (!f) return;
    imp.text = await f.text();
    imp.name = f.name;
    imp.account ||= accounts[0]?.id ?? "";
    importing = true;
  }

  async function runImport(e: Event) {
    e.preventDefault();
    let acc = imp.account;
    if (!acc) acc = (await call<{ id: string }>("put", { kind: "account", value: { name: imp.name.replace(/\.\w+$/, ""), kind: "checking", currency: ui.currency } })).id;
    const r = await call<{ added: number; total: number }>("import", { account: acc, text: imp.text, options: { day_first: imp.day_first, negate: imp.negate } });
    toast(t("imported", { added: r.added, total: r.total }));
    importing = false;
    refresh();
  }

  async function setRandom(value: "" | "yes" | "no") {
    await call("set_random", { id: editing.id, value });
    editing = { ...editing, random: value, is_random: value === "yes" || (value === "" && editing.is_random) };
    toast(t("saved"));
    refresh();
  }

  async function remove(id: string) {
    await call("delete", { kind: "txn", id });
    editing = null;
    refresh();
  }
</script>

<svelte:window onkeydown={(e) => { if ((e.metaKey || e.ctrlKey) && e.key === "f") { e.preventDefault(); search?.focus(); } }} />

<header class="vh">
  <h1>{t("nav.transactions")}</h1>
  <input type="search" placeholder={t("search")} bind:value={q} bind:this={search} aria-label={t("search")} />
  <select bind:value={account} aria-label={t("account")}><option value="">{t("allAccounts")}</option>{#each accounts as a}<option value={a.id}>{a.name}</option>{/each}</select>
  <select bind:value={category} aria-label={t("category")}><option value="">{t("allCategories")}</option>{#each cats as c}<option value={c.id}>{c.name}</option>{/each}</select>
  {#if ui.settings.features?.random_detection !== false}<label class="row small"><input type="checkbox" bind:checked={onlyRandom} /> {t("txn.onlyRandom")}</label>{/if}
  <button class="btn" onclick={choose}><Icon name="import" />{t("import")}</button>
  <button class="btn primary" onclick={() => { draft.account ||= accounts[0]?.id ?? ""; adding = true; }}><Icon name="plus" />{t("add")}</button>
</header>

<div class="ld" class:side class:three={layout.panes > 2 && !!editing}>
<section class="card flush list">
  {#if data.items.length}
    <div class="tscroll"><table class="data">
      <thead><tr><th class="c-date">{t("date")}</th><th>{t("vendor")}</th><th class="c-cat">{t("category")}</th><th class="c-acct">{t("account")}</th><th class="r">{t("amount")}</th></tr></thead>
      <tbody>
        {#each data.items as x (x.id)}
          <tr onclick={() => { editing = x; scope = "vendor"; }} class="click" class:sel={editing?.id === x.id} aria-selected={editing?.id === x.id} tabindex="0" onkeydown={(e) => e.key === "Enter" && (editing = x)}>
            <td class="nowrap c-date">{day(x.date)}</td>
            <td><div>{x.vendor_name || x.payee}</div>{#if x.pending}<span class="chip">{t("pending")}</span>{/if}{#if x.is_random}<span class="chip warn" title={t("txn.randomHelp")}>{t("txn.random")}</span>{/if}<div class="faint small">{x.payee}<span class="d-date"> · {day(x.date)}</span></div></td>
            <td class="c-cat"><span class="chip">{catName(x.category_final)}</span></td>
            <td class="muted c-acct">{accName(x.account)}</td>
            <td class="r num {x.amount > 0 ? 'good' : ''}">{money(x.amount, { cents: true, sign: true })}</td>
          </tr>
        {/each}
      </tbody>
    </table></div>
    {#if data.total > data.items.length}<div class="more"><button class="btn" onclick={() => (limit += 200)}>{t("showMore", { n: data.total - data.items.length })}</button></div>{/if}
  {:else}
    <div class="empty"><EmptyArt kind="receipt" /><p>{t("noTxns")}</p><button class="btn primary" onclick={choose}>{t("importFile")}</button></div>
  {/if}
</section>

{#if side}
  <aside class="card detail" aria-label={editing ? editing.vendor_name : t("txn.pick")}>
    {#if editing}
      <h2>{editing.vendor_name || editing.payee}</h2>
      {@render editor()}
      {#if layout.panes < 3}{@render vendorHistory()}{/if}
    {:else}
      <div class="empty"><Icon name="transactions" size={28} /><p><b>{t("txn.pick")}</b><br /><span class="faint">{t("txn.pickHelp")}</span></p></div>
    {/if}
  </aside>
  {#if layout.panes > 2 && editing}<aside class="card extra">{@render vendorHistory()}</aside>{/if}
{/if}
</div>

{#snippet editor()}
    <p class="muted">{editing.payee} · {day(editing.date, "long")} · <strong class="num">{money(editing.amount, { cents: true })}</strong></p>
    <div class="seg" role="group" aria-label={t("applyTo")}>
      <button aria-pressed={scope === "vendor"} onclick={() => (scope = "vendor")}>{t("allFromVendor")}</button>
      <button aria-pressed={scope === "one"} onclick={() => (scope = "one")}>{t("justThisOne")}</button>
    </div>
    <div class="line"><span>{t("txn.randomQ")}<small class="faint">{t("txn.randomHelp")}</small></span>
      <div class="seg" role="group" aria-label={t("txn.randomQ")}>
        <button aria-pressed={!editing.random} onclick={() => setRandom("")}>{t("txn.auto")}{#if !editing.random && editing.is_random} ✓{/if}</button>
        <button aria-pressed={editing.random === "yes"} onclick={() => setRandom("yes")}>{t("txn.isRandom")}</button>
        <button aria-pressed={editing.random === "no"} onclick={() => setRandom("no")}>{t("txn.notRandom")}</button>
      </div></div>
    <div class="catgrid">
      {#each cats as c}
        <button class="btn" class:primary={c.id === editing.category_final} onclick={() => saveCategory(c.id)}><span class="dot" style:background={c.color}></span>{c.name}</button>
      {/each}
    </div>
    <footer><button class="btn danger" onclick={() => remove(editing.id)}><Icon name="trash" />{t("delete")}</button><span class="spacer"></span><button class="btn" onclick={() => (editing = null)}>{t("done")}</button></footer>
{/snippet}

{#snippet vendorHistory()}
  <section class="history" aria-label={t("txn.fromVendor", { vendor: editing.vendor_name || editing.payee })}>
    <h3>{t("txn.fromVendor", { vendor: editing.vendor_name || editing.payee })}</h3>
    {#if history.length}
      <ul class="list">
        {#each history as h (h.id)}
          <li><button class="hrow" onclick={() => (editing = h)}><span class="grow">{day(h.date)}<span class="sub"> · {catName(h.category_final)}</span></span><span class="num {h.amount > 0 ? 'good' : ''}">{money(h.amount, { cents: true, sign: true })}</span></button></li>
        {/each}
      </ul>
    {:else}
      <p class="faint">{t("txn.noHistory")}</p>
    {/if}
  </section>
{/snippet}

<Sheet bind:open={() => !!editing && !side, (v) => { if (!v && !side) editing = null; }} title={editing?.vendor_name || ""}>
  {#if editing}
    {@render editor()}
    {@render vendorHistory()}
  {/if}
</Sheet>

<Sheet bind:open={adding} title={t("addTxn")}>
  <form onsubmit={add} class="stack">
    <label class="field"><span>{t("vendor")}</span><input type="text" bind:value={draft.payee} required /></label>
    <div class="grid cols-2">
      <label class="field"><span>{t("amountHint")}</span><input type="text" inputmode="decimal" bind:value={draft.amount} required /></label>
      <label class="field"><span>{t("date")}</span><input type="date" bind:value={draft.date} required /></label>
    </div>
    <label class="field"><span>{t("account")}</span><select bind:value={draft.account} required>{#each accounts as a}<option value={a.id}>{a.name}</option>{/each}</select></label>
    <label class="field"><span>{t("memo")}</span><input type="text" bind:value={draft.memo} /></label>
    <footer><button type="button" class="btn" onclick={() => (adding = false)}>{t("cancel")}</button><button class="btn primary">{t("add")}</button></footer>
  </form>
</Sheet>

<Sheet bind:open={importing} title={t("importTitle", { name: imp.name })}>
  <form onsubmit={runImport} class="stack">
    <label class="field"><span>{t("intoAccount")}</span>
      <select bind:value={imp.account}><option value="">{t("newAccount")}</option>{#each accounts as a}<option value={a.id}>{a.name}</option>{/each}</select></label>
    <label class="row"><input type="checkbox" bind:checked={imp.day_first} /> {t("dayFirst")}</label>
    <label class="row"><input type="checkbox" bind:checked={imp.negate} /> {t("negate")}</label>
    <p class="faint small">{t("importNote")}</p>
    <footer><button type="button" class="btn" onclick={() => (importing = false)}>{t("cancel")}</button><button class="btn primary">{t("import")}</button></footer>
  </form>
</Sheet>

<style>
  .flush { padding: 4px 8px; overflow-x: auto; }
  /* List and detail: side by side from two panes, plus the vendor's history from three. */
  .ld { display: grid; gap: 16px; grid-template-columns: minmax(0, 1fr); align-items: start; }
  .ld.side { grid-template-columns: minmax(0, 1fr) minmax(300px, 400px); }
  :global(html[data-w="medium"]) .ld.side { grid-template-columns: minmax(0, 1fr) minmax(260px, 320px); }
  .ld.side.three { grid-template-columns: minmax(0, 1fr) minmax(340px, 460px) minmax(280px, 360px); }
  .detail, .extra { position: sticky; top: 0; max-height: calc(100dvh - 120px - var(--kb, 0px)); overflow: auto; display: grid; gap: 12px; align-content: start; }
  .detail h2 { font-size: 17px; }
  .detail .empty { padding: 40px 10px; }
  .sel td { background: var(--accent-soft) !important; }
  :global(html[data-panes="1"]) .sel td { background: none !important; }
  :global(html[data-panes="2"]:is([data-w="medium"], [data-w="expanded"])) .c-acct { display: none; }
  :global(html[data-panes="2"][data-w="medium"]) .c-cat, :global(html[data-panes="2"][data-w="medium"]) .c-date { display: none; }
  /* With the date column hidden, the date moves under the vendor. */
  .d-date { display: none; }
  :global(html[data-panes="2"][data-w="medium"]) .d-date { display: inline; }
  .history { margin-top: 8px; }
  .history h3 { font-size: 13px; color: var(--text-2); margin-bottom: 2px; }
  .hrow { all: unset; display: flex; align-items: center; gap: 10px; width: 100%; cursor: pointer; }
  .hrow:hover .grow { color: var(--accent); }
  .hrow:focus-visible { outline: 2px solid var(--accent); border-radius: 6px; }
  :global(html[data-w="compact"]) input[type="search"] { flex: 1 1 100%; width: auto; }
  .click { cursor: default; }
  .nowrap { white-space: nowrap; }
  .small { font-size: 11.5px; }
  .more { text-align: center; padding: 10px; }
  .line { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin: 8px 0 12px; flex-wrap: wrap; }
  .line span { display: grid; }
  .line small { font-size: 11.5px; }
  .catgrid { display: flex; flex-wrap: wrap; gap: 6px; }
  input[type="search"] { width: 200px; }
</style>
