<script lang="ts">
  import { call } from "../lib/core";
  import { money, pct, ago } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { refreshPrices, fetchNews } from "../lib/automation";
  import { featureOn } from "../lib/state.svelte";
  import { toneColor, toneWeight } from "../lib/tone";
  import Md from "../components/Md.svelte";
  import Sheet from "../components/Sheet.svelte";
  import { openExternal } from "../lib/platform";
  import Icon from "../components/Icon.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";
  import BarList from "../components/BarList.svelte";

  let holdings = $state<any[]>([]);
  let accounts = $state<any[]>([]);
  let open = $state(false);
  let draft = $state<any>({});
  let busy = $state(false);
  const CLASSES = ["stock", "etf", "fund", "crypto", "bond", "cash"];

  // Which accounts to look at; empty means all of them. Remembered on this device.
  let scope = $state<string[]>(JSON.parse(localStorage.getItem("fb.investScope") || "[]"));
  let a = $state<any>(null);
  let news = $state<any>(null);
  let newsBusy = $state(false);
  let newsError = $state("");
  $effect(() => {
    ui.rev;
    const ids = [...scope];
    call("invest", { accounts: ids }).then((r) => (a = r));
  });
  function toggle(id: string) {
    scope = id === "" ? [] : scope.includes(id) ? scope.filter((x) => x !== id) : [...scope, id];
    localStorage.setItem("fb.investScope", JSON.stringify(scope));
  }
  function only(id: string) {
    scope = [id];
    localStorage.setItem("fb.investScope", JSON.stringify(scope));
  }
  async function loadNews(force = false) {
    newsBusy = true;
    newsError = "";
    try {
      news = await fetchNews(force);
    } catch (e: any) {
      newsError = e.message;
    } finally {
      newsBusy = false;
    }
  }
  $effect(() => {
    if (featureOn("market_news") && !news && !newsBusy) loadNews();
  });
  async function enableNews() {
    await call("set_feature", { id: "market_news", on: true });
    ui.settings = await call("settings");
  }
  async function dismissIdea(id: string) {
    await call("dismiss_tip", { id: "idea:" + id });
    refresh();
  }
  const scoped = $derived(scope.length ? holdings.filter((h) => scope.includes(h.account)) : holdings);
  const multi = $derived((a?.accounts?.length ?? 0) > 1);
  const MIX_COLORS: Record<string, string> = { us_stock: "var(--series-1)", intl_stock: "var(--series-2)", bond: "var(--series-3, #8a63d2)", real_estate: "var(--series-4, #2aa198)", crypto: "var(--series-5, #d4a017)", cash: "var(--text-3)", other: "var(--line-strong)" };
  $effect(() => {
    ui.rev;
    call("list", { kind: "holding" }).then((h) => (holdings = h));
    call("list", { kind: "account" }).then((a) => (accounts = a.filter((x: any) => ["investment", "retirement", "crypto"].includes(x.kind))));
  });

  const val = (h: any) => Math.round(h.quantity * h.price * 100);
  const byClass = $derived((a?.mix ?? []).filter((m: any) => m.value > 0).map((m: any) => ({ id: m.asset, name: m.name, amount: m.value, color: MIX_COLORS[m.asset] })));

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

{#if accounts.length > 1}
  <div class="scope row wrap" role="group" aria-label={t("inv.scope")}>
    <button class="chip" aria-pressed={!scope.length} onclick={() => toggle("")}>{t("inv.allAccounts")}</button>
    {#each accounts as acc (acc.id)}
      <button class="chip" aria-pressed={scope.includes(acc.id)} onclick={() => toggle(acc.id)}>{acc.name}</button>
    {/each}
  </div>
{/if}

{#if a}
  <div class="grid cols-3 kpis">
    <div class="card kpi"><span class="label">{t("marketValue")}</span><span class="value num">{money(a.total)}</span></div>
    <div class="card kpi"><span class="label">{t("gain")}</span>
      <span class="value num" style:color={a.gain == null ? undefined : toneColor(a.gain_pct ?? 0, 30)}>{a.gain == null ? "—" : money(a.gain, { sign: true })} {#if a.gain_pct != null}<small>({a.gain_pct}%)</small>{/if}</span></div>
    <div class="card kpi"><span class="label">{t("inv.fees")}</span>
      <span class="value num" style:color={a.fee == null ? undefined : toneColor(0.15 - a.fee, 0.3)}>{a.fee == null ? "—" : `${a.fee.toFixed(2)}%`} {#if a.fee_yearly != null}<small>{t("inv.perYear", { amount: money(a.fee_yearly, { cents: false }) })}</small>{/if}</span></div>
  </div>

  {#if a.insights.length}
    <section class="card insights">
      <header><h3>{t("inv.whatStandsOut")}</h3></header>
      <ul>{#each a.insights as s}<li><Md text={s} tag="span" /></li>{/each}</ul>
    </section>
  {/if}

  {#if multi}
    <section class="card flush accts">
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("account")}</th><th class="r">{t("value")}</th><th class="r">{t("inv.share")}</th><th class="r">{t("gain")}</th><th class="hide-sm">{t("inv.top")}</th></tr></thead>
        <tbody>
          {#each a.accounts as acc (acc.id)}
            <tr class="click" onclick={() => only(acc.id)} tabindex="0" onkeydown={(e) => e.key === "Enter" && only(acc.id)} title={t("inv.focus")}>
              <td><strong>{acc.name}</strong> <span class="faint small-i">{t("kind." + acc.kind)}</span></td>
              <td class="r"><strong>{money(acc.value)}</strong></td><td class="r">{acc.share}%</td>
              <td class="r" style:color={acc.gain_pct == null ? undefined : toneColor(acc.gain_pct, 30)} style:font-weight={toneWeight(acc.gain_pct ?? 0, 30)}>{acc.gain == null ? "—" : `${money(acc.gain, { sign: true })} (${acc.gain_pct}%)`}</td>
              <td class="muted hide-sm">{acc.top ?? "—"}</td>
            </tr>
          {/each}
        </tbody>
      </table></div>
    </section>
  {/if}

  {#if a.ideas?.length}
    <section class="card ideas">
      <header><h3>{t("inv.ideas")}</h3></header>
      <ul class="list">
        {#each a.ideas as i (i.id)}
          <li><span class="grow"><span class="title strong" class:bad={i.tone === "bad"}>{i.title}</span><Md text={i.detail} cls="sub" /></span>
            <button class="icon-btn" onclick={() => dismissIdea(i.id)} aria-label={t("brief.dismiss")} title={t("brief.dismiss")}><Icon name="close" size={14} /></button></li>
        {/each}
      </ul>
      <p class="faint small">{t("inv.disclaimer")}</p>
    </section>
  {/if}
{/if}

<div class="grid cols-3">
  <section class="card span2 flush">
    {#if scoped.length}
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("symbol")}</th><th class="hide-sm">{t("name")}</th>{#if multi}<th>{t("account")}</th>{/if}<th class="r">{t("shares")}</th><th class="r">{t("price")}</th><th class="r">{t("value")}</th><th class="r">{t("inv.weight")}</th><th class="r">{t("gain")}</th></tr></thead>
        <tbody>
          {#each [...scoped].sort((x, y) => val(y) - val(x)) as h (h.id)}
            {@const g = val(h) - (h.cost_basis ?? 0)}
            {@const gp = h.cost_basis ? (g / h.cost_basis) * 100 : 0}
            <tr class="click" onclick={() => edit(h)} tabindex="0" onkeydown={(e) => e.key === "Enter" && edit(h)}>
              <td><strong>{h.symbol || "—"}</strong></td><td class="muted hide-sm">{h.name}</td>
              {#if multi}<td class="muted">{accounts.find((x) => x.id === h.account)?.name ?? ""}</td>{/if}
              <td class="r">{ui.hideAmounts ? "•••" : h.quantity}</td><td class="r">{money(Math.round(h.price * 100), { cents: true })}</td>
              <td class="r"><strong>{money(val(h))}</strong></td>
              <td class="r">{a?.total ? `${((val(h) / a.total) * 100).toFixed(1)}%` : "—"}</td>
              <td class="r" style:color={h.cost_basis ? toneColor(gp, 30) : undefined} style:font-weight={toneWeight(gp, 30)}>{h.cost_basis ? `${money(g, { sign: true })} (${gp.toFixed(1)}%)` : "—"}</td>
            </tr>
          {/each}
        </tbody>
      </table></div>
    {:else}
      <div class="empty"><EmptyArt kind="chart" /><p>{t("noHoldings")}</p><button class="btn primary" onclick={() => edit()}>{t("addHolding")}</button></div>
    {/if}
  </section>
  <section class="card" aria-labelledby="alloc">
    <header><h3 id="alloc">{t("allocation")}</h3></header>
    {#if byClass.length}<BarList items={byClass} total={a?.total ?? 0} />{:else}<p class="empty">—</p>{/if}
    <p class="faint small">{t("pricesPrivacy")}</p>
  </section>
</div>

<section class="card news" aria-labelledby="news">
  <header><h3 id="news">{t("news.title")}</h3>
    {#if featureOn("market_news")}<button class="btn plain" onclick={() => loadNews(true)} disabled={newsBusy}><Icon name="sync" />{t("news.refresh")}</button>{/if}
  </header>
  {#if !featureOn("market_news")}
    <p class="muted">{t("news.off")}</p>
    <button class="btn" onclick={enableNews}>{t("news.turnOn")}</button>
  {:else if newsError}
    <p class="muted">{newsError}</p>
  {:else if !news}
    <p class="muted">{t("news.loading")}</p>
  {:else}
    <div class="grid cols-2">
      {#each news.symbols as g (g.symbol)}
        <div class="ng">
          <Md text={g.read} cls="strong" />
          <ul class="nl">{#each g.items as it}<li><a href={it.link} onclick={(e) => { e.preventDefault(); openExternal(it.link); }}>{it.title}</a> <span class="faint">{it.source}{it.date ? ` · ${it.date.slice(5)}` : ""}</span></li>{/each}</ul>
        </div>
      {/each}
      {#if news.market.length}
        <div class="ng">
          <p class="strong">{t("news.market")}</p>
          <ul class="nl">{#each news.market as it}<li><a href={it.link} onclick={(e) => { e.preventDefault(); openExternal(it.link); }}>{it.title}</a> <span class="faint">{it.source}</span></li>{/each}</ul>
        </div>
      {/if}
    </div>
    <p class="faint small">{news.note} {t("news.privacy")}</p>
  {/if}
</section>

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
  :global(html:is([data-layout="phone"], [data-w="compact"])) .span2 { grid-column: auto; }
  .flush { padding: 4px 8px; overflow-x: auto; }
  .small { font-size: 11.5px; margin-top: 12px; }
  small { font-size: 12px; font-weight: 500; }
  .scope { gap: 6px; margin-bottom: 14px; }
  .scope .chip { border: 0.5px solid var(--line-strong); cursor: pointer; padding: 4px 12px; font-size: 13px; }
  .scope .chip[aria-pressed="true"] { background: var(--accent-soft); color: var(--accent); border-color: transparent; font-weight: 600; }
  .insights ul { margin: 0; padding-left: 18px; display: grid; gap: 6px; line-height: 1.5; }
  .insights, .accts, .ideas { margin-bottom: 14px; }
  .small-i { font-size: 12px; }
  .ideas .title.bad { color: var(--bad); }
  .news { margin-top: 14px; }
  .ng { min-width: 0; }
  .nl { margin: 6px 0 0; padding-left: 16px; display: grid; gap: 6px; font-size: 13.5px; line-height: 1.4; }
  .nl a { color: var(--text); text-decoration: none; }
  .nl .faint { white-space: nowrap; }
  :global(html[data-w="compact"]) .hide-sm { display: none; }
  .nl a:hover { text-decoration: underline; }
</style>
