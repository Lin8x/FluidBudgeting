<script lang="ts">
  import { call } from "../lib/core";
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";
  import LineChart from "../components/LineChart.svelte";
  import Expand from "../components/Expand.svelte";

  const KINDS = ["checking", "savings", "credit", "investment", "retirement", "crypto", "loan", "mortgage", "property", "vehicle", "cash", "other"];
  const GROUPS: [string, string[]][] = [["cash", ["checking", "savings", "cash"]], ["investments", ["investment", "retirement", "crypto"]], ["property", ["property", "vehicle", "other"]], ["debts", ["credit", "loan", "mortgage"]]];

  let nw = $state<any>(null);
  let accounts = $state<any[]>([]);
  let links = $state<any[]>([]);
  let history = $state<any[]>([]);
  let open = $state(false);
  let draft = $state<any>({});

  $effect(() => {
    ui.rev;
    call("net_worth").then((r) => (nw = r));
    call("list", { kind: "account" }).then((a) => (accounts = a));
    call("list", { kind: "link" }).then((l) => (links = l.sort((a: any, b: any) => a.name.localeCompare(b.name))));
    call("list", { kind: "snapshot" }).then((s) => (history = s.sort((a: any, b: any) => a.id.localeCompare(b.id)).map((h: any) => ({ x: h.id, y: h.assets + h.liabilities }))));
  });

  const value = (id: string) => nw?.accounts.find((a: any) => a.id === id);

  function edit(a?: any) {
    draft = a ? { ...a, balance: (a.balance / 100).toFixed(2), contribution: ((a.contribution ?? 0) / 100).toFixed(0), credit_limit: a.credit_limit ? (a.credit_limit / 100).toFixed(0) : "", min_payment: a.min_payment ? (a.min_payment / 100).toFixed(0) : "", apr: a.apr || "", due_day: a.due_day || "" } : { name: "", kind: "checking", currency: ui.currency, balance: "", growth_rate: 0, contribution: "0", credit_limit: "", min_payment: "", apr: "", due_day: "", link: "", balance_date: new Date().toISOString().slice(0, 10) };
    open = true;
  }
  async function save(e: Event) {
    e.preventDefault();
    const liability = ["credit", "loan", "mortgage"].includes(draft.kind);
    let bal = Math.round(parseFloat(draft.balance || "0") * 100);
    if (liability && bal > 0) bal = -bal;
    await call("put", { kind: "account", value: { ...draft, balance: bal, contribution: Math.round(parseFloat(draft.contribution || "0") * 100), growth_rate: Number(draft.growth_rate) || 0, credit_limit: Math.round(parseFloat(draft.credit_limit || "0") * 100) || 0, min_payment: Math.round(parseFloat(draft.min_payment || "0") * 100) || 0, apr: Number(draft.apr) || 0, due_day: Math.min(31, Math.max(0, parseInt(draft.due_day || "0", 10) || 0)), balance_date: ["simplefin", "snaptrade"].includes(draft.source) ? draft.balance_date : new Date().toISOString().slice(0, 10) } });
    open = false;
    refresh();
  }
  async function remove() {
    await call("delete", { kind: "account", id: draft.id });
    open = false;
    toast(t("deleted"));
    refresh();
  }
  function openApp(a: any) {
    const l = links.find((x) => x.id === a.link);
    if (l?.web) openExternal(l.web);
  }
</script>

<header class="vh">
  <h1>{t("nav.accounts")}</h1>
  <button class="btn primary" onclick={() => edit()}><Icon name="plus" />{t("addAccount")}</button>
</header>

{#if nw}
  <section class="card top">
    <div class="row wrap">
      <div class="kpi"><span class="label">{t("netWorth")}</span><span class="hero num">{money(nw.net, { cents: false })}</span></div>
      <span class="spacer"></span>
      <div class="kpi"><span class="label">{t("cashLabel")}</span><span class="value num">{money(nw.cash, { compact: true })}</span></div>
      <div class="kpi"><span class="label">{t("investments")}</span><span class="value num">{money(nw.investments, { compact: true })}</span></div>
      <div class="kpi"><span class="label">{t("property")}</span><span class="value num">{money(nw.property, { compact: true })}</span></div>
      <div class="kpi"><span class="label">{t("debts")}</span><span class="value num">{money(nw.liabilities, { compact: true })}</span></div>
    </div>
    <Expand title={t("chart.netWorth")}>{#snippet children(big)}<LineChart points={history} label={t("chart.netWorth")} xfmt={(x) => day(x, big ? "long" : "short")} height={big ? 420 : 140} />{/snippet}</Expand>
  </section>

  <div class="grid cols-2">
    {#each GROUPS as [g, kinds]}
      {@const list = accounts.filter((a) => kinds.includes(a.kind) && !a.archived)}
      {#if list.length}
        <section class="card" aria-labelledby="g-{g}">
          <header><h3 id="g-{g}">{t("group." + g)}</h3><span class="num muted">{money(list.reduce((s, a) => s + (value(a.id)?.value ?? 0), 0))}</span></header>
          <ul class="list">
            {#each list as a (a.id)}
              {@const v = value(a.id)}
              <li>
                <button class="grow linkish" onclick={() => edit(a)}>
                  <div class="title">{a.name}{#if a.hidden} <span class="chip">{t("hiddenFromTotals")}</span>{/if}</div>
                  <div class="sub">{t("kind." + a.kind)}{#if ["simplefin", "snaptrade"].includes(a.source)} · <Icon name="sync" size={11} /> {t("autoSynced")}{:else if v?.estimated} · {t("estimated", { rate: a.growth_rate })}{/if}{#if a.kind === "credit" && a.credit_limit} · {t("acct.used", { pct: Math.round((Math.abs(a.balance) / a.credit_limit) * 100) })}{/if}{#if a.apr} · {a.apr}% APR{/if}</div>
                </button>
                <strong class="num">{money(v?.value ?? a.balance)}</strong>
                {#if a.link}<button class="icon-btn" title={t("openApp")} onclick={() => openApp(a)}><Icon name="open" /></button>{/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    {/each}
  </div>
  {#if !accounts.length}<div class="empty card"><EmptyArt kind="coins" /><p>{t("noAccounts")}</p><button class="btn primary" onclick={() => (ui.view = "settings")}>{t("connectBank")}</button></div>{/if}
{/if}

<Sheet bind:open title={draft.id ? draft.name : t("addAccount")}>
  <form onsubmit={save} class="stack">
    <label class="field"><span>{t("name")}</span><input type="text" bind:value={draft.name} required /></label>
    <div class="grid cols-2">
      <label class="field"><span>{t("type")}</span><select bind:value={draft.kind}>{#each KINDS as k}<option value={k}>{t("kind." + k)}</option>{/each}</select></label>
      <label class="field"><span>{["property", "vehicle", "other"].includes(draft.kind) ? t("valueToday") : t("balance")}</span><input type="text" inputmode="decimal" bind:value={draft.balance} disabled={["simplefin", "snaptrade"].includes(draft.source)} /></label>
    </div>
    {#if ["credit", "loan", "mortgage"].includes(draft.kind)}
      <div class="grid cols-3">
        {#if draft.kind === "credit"}<label class="field"><span>{t("acct.limit")}</span><input type="text" inputmode="decimal" bind:value={draft.credit_limit} /></label>{/if}
        <label class="field"><span>{t("acct.apr")}</span><input type="number" step="0.01" min="0" max="80" bind:value={draft.apr} placeholder={draft.kind === "credit" ? "22" : draft.kind === "loan" ? "9" : "6.5"} /></label>
        <label class="field"><span>{t("acct.min")}</span><input type="text" inputmode="decimal" bind:value={draft.min_payment} placeholder={t("acct.auto")} /></label>
        <label class="field"><span>{t("acct.dueDay")}</span><input type="text" inputmode="numeric" bind:value={draft.due_day} /></label>
      </div>
      <p class="faint small">{t("acct.debtHelp")}</p>
    {/if}
    <div class="grid cols-2">
      <label class="field"><span>{t("growthRate")}</span><input type="number" step="0.1" bind:value={draft.growth_rate} /></label>
      <label class="field"><span>{t("contribution")}</span><input type="number" step="1" bind:value={draft.contribution} /></label>
    </div>
    <label class="field"><span>{t("linkedApp")}</span><select bind:value={draft.link}><option value="">{t("none")}</option>{#each links as l}<option value={l.id}>{l.name}</option>{/each}</select></label>
    <label class="row"><input class="switch" type="checkbox" bind:checked={draft.hidden} /> {t("hideFromTotals")}</label>
    <p class="faint small">{t("growthHelp")}</p>
    <footer>{#if draft.id}<button type="button" class="btn danger" onclick={remove}>{t("delete")}</button><span class="spacer"></span>{/if}
      <button type="button" class="btn" onclick={() => (open = false)}>{t("cancel")}</button><button class="btn primary">{t("save")}</button></footer>
  </form>
</Sheet>

<style>
  .top { margin-bottom: 14px; display: grid; gap: 12px; }
  .top .row { gap: 26px; }
  .linkish { all: unset; display: block; flex: 1; min-width: 0; cursor: default; }
  .linkish:focus-visible { outline: 2px solid var(--accent); border-radius: 4px; }
  .small { font-size: 11.5px; }
</style>
