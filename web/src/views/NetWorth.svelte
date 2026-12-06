<script lang="ts">
  // Net worth split by account type, tax treatment or how fast the money can be spent.
  import { call } from "../lib/core";
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui } from "../lib/state.svelte";
  import { LENS_KEYS, lensColor, lensName, typeLabel } from "../lib/acct";
  import TypeBar from "../components/TypeBar.svelte";
  import Md from "../components/Md.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";

  let nw = $state<any>(null);
  let mix = $state<any>(null);
  let lens = $state(localStorage.getItem("fb.nwLens") || "type");
  let afterTax = $state(false);
  let rate = $state<number | null>(null);
  let hl = $state("");

  $effect(() => {
    ui.rev;
    call("net_worth").then((r) => (nw = r));
    call("account_mix").then((m) => (mix = m));
  });
  $effect(() => localStorage.setItem("fb.nwLens", lens));

  const taxRate = $derived(rate ?? nw?.tax_rate ?? 22);
  const keep = (a: any) => (afterTax && a.tax === "pre_tax" ? Math.round(a.value * (1 - taxRate / 100)) : a.value);
  const assets = $derived(nw ? nw.accounts.filter((a: any) => a.group !== "debt" && a.value > 0) : []);
  const debts = $derived(nw ? nw.accounts.filter((a: any) => a.group === "debt" || a.value < 0) : []);
  const keyOf = (a: any) => (lens === "tax" ? a.tax : lens === "access" ? a.access : a.group);
  const slices = $derived((LENS_KEYS[lens] ?? []).map((k) => ({ key: k, list: assets.filter((a: any) => keyOf(a) === k) })).map((s) => ({ ...s, value: s.list.reduce((n: number, a: any) => n + keep(a), 0) })).filter((s) => s.list.length));
  const own = $derived(slices.reduce((n, s) => n + s.value, 0));
  const owe = $derived(nw ? nw.liabilities : 0);
  const cut = $derived(nw ? Math.round(nw.pre_tax * (taxRate / 100)) : 0);
  const net = $derived(own + owe);
</script>

<header class="vh"><h1>{t("nav.networth")}</h1></header>

{#if nw && !nw.accounts.length}
  <div class="empty card"><EmptyArt kind="coins" /><p>{t("noAccounts")}</p><button class="btn primary" onclick={() => (ui.view = "accounts")}>{t("addAccount")}</button></div>
{:else if nw}
  <section class="card nwh">
    <div class="row wrap top">
      <div class="kpi"><span class="label">{afterTax ? t("nw.afterTaxTitle") : t("netWorth")}</span><span class="hero num">{money(net, { cents: false })}</span></div>
      <div class="kpi"><span class="label">{t("nw.own")}</span><span class="value num">{money(own, { cents: false })}</span></div>
      <div class="kpi"><span class="label">{t("nw.owe")}</span><span class="value num">{money(owe, { cents: false })}</span></div>
      <span class="spacer"></span>
      <div class="seg" role="group" aria-label={t("nw.splitBy")}>
        {#each ["type", "tax", "access"] as l}<button aria-pressed={lens === l} onclick={() => (lens = l)}>{t("nw.lens." + l)}</button>{/each}
      </div>
    </div>
    <TypeBar slices={slices} {lens} bind:hl />
    {#if debts.length}
      <div class="debt-line"><span class="muted">{t("nw.debts")}</span>
        <div class="dbar">{#each debts as d (d.id)}<i title="{d.name}: {money(d.value, { cents: false })}" style:width="{own ? Math.min(100, (Math.abs(d.value) / own) * 100) : 0}%"></i>{/each}</div>
        <b class="num">{money(owe, { cents: false })}</b></div>
    {/if}
    <div class="at">
      <label class="row nowrap"><input class="switch" type="checkbox" bind:checked={afterTax} /> <b>{t("nw.afterTax")}</b></label>
      <span class="faint grow">{afterTax ? t("nw.afterTaxOn", { keep: 100 - taxRate, cut: money(cut, { cents: false }) }) : t("nw.afterTaxOff")}</span>
      {#if afterTax}<label class="row nowrap faint">{t("nw.taxRate")} <input class="rate" type="number" min="0" max="50" value={taxRate} oninput={(e) => (rate = Math.max(0, Math.min(50, Number((e.target as HTMLInputElement).value) || 0)))} />%</label>{/if}
    </div>
  </section>

  <div class="grid cols-2 two">
    <section class="card">
      <header><h3>{t("nw.by", { lens: t("nw.lens." + lens).toLowerCase() })}</h3></header>
      <table class="t">
        <tbody>
          {#each slices as s (s.key)}
            <tr class="gh" class:hl={hl === s.key} onpointerenter={() => (hl = s.key)} onpointerleave={() => (hl = "")}><td colspan="2"><i class="dot" style:background={lensColor(lens, s.key)}></i>{lensName(lens, s.key)}</td><td class="num">{money(s.value, { cents: false })}</td></tr>
            {#each s.list as a (a.id)}
              <tr><td class="in">{a.name}</td><td class="faint">{a.needs_type ? t("at.looksLike", { type: typeLabel(a.subtype) }) : typeLabel(a.subtype)}</td><td class="num">{money(keep(a))}</td></tr>
            {/each}
          {/each}
          <tr class="tot"><td colspan="2">{t("nw.debts")}</td><td class="num">{money(owe)}</td></tr>
          <tr class="tot"><td colspan="2">{afterTax ? t("nw.totalAfterTax") : t("nw.total")}</td><td class="num">{money(net)}</td></tr>
        </tbody>
      </table>
    </section>
    <div class="stack">
      <section class="card">
        <header><h3>{t("nw.limitsTitle", { year: mix?.year ?? new Date().getFullYear() })}</h3></header>
        {#if mix?.limits.length}
          <div class="limits">
            {#each mix.limits as l (l.family)}
              <div class="lim">
                <div class="row"><span class="grow">{t("nw.lim." + l.family)}</span><span class="num"><b>{money(l.contributed, { cents: false })}</b> <span class="faint">{t("nw.of", { limit: money(l.limit, { cents: false }) })}</span></span></div>
                <div class="bar"><i class:full={l.contributed >= l.limit} style:width="{Math.min(100, (l.contributed / Math.max(1, l.limit)) * 100)}%"></i></div>
                <span class="faint small">{l.contributed >= l.limit ? t("nw.maxed") : t("nw.left", { left: money(l.limit - l.contributed, { cents: false }), due: day(l.due, "long") })}</span>
              </div>
            {/each}
          </div>
        {:else}<p class="faint">{t("nw.limitsEmpty")}</p>{/if}
      </section>
      <section class="card"><header><h3>{t("nw.meaning")}</h3></header><Md text={t("nw.meaningBody")} /></section>
    </div>
  </div>
{/if}

<style>
  .nwh { display: grid; gap: 12px; margin-bottom: 14px; }
  .top { gap: 10px 26px; align-items: end; }
  .debt-line { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: 10px; align-items: center; font-size: 12.5px; }
  .dbar { display: flex; gap: 2px; height: 10px; border-radius: 5px; overflow: hidden; background: var(--track); }
  .dbar i { background: var(--bad); opacity: 0.8; }
  .at { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; font-size: 13px; }
  .at .grow { flex: 1 1 240px; }
  .nowrap { white-space: nowrap; }
  .rate { width: 60px; height: 28px; text-align: right; border-radius: 7px; border: 0.5px solid var(--line-strong); background: var(--card); }
  .two { align-items: start; }
  .t { width: 100%; border-collapse: collapse; font-size: 13px; }
  .t td { padding: 7px 0; border-bottom: 0.5px solid var(--line); }
  .t td.num { text-align: right; }
  .t .in { padding-left: 16px; }
  .t .gh td { font-weight: 650; padding-top: 12px; }
  .t .gh.hl td { color: var(--accent); }
  .t .tot td { font-weight: 650; border-bottom: 0; }
  .dot { display: inline-block; width: 9px; height: 9px; border-radius: 3px; margin-right: 7px; }
  .limits { display: grid; gap: 12px; }
  .lim { display: grid; gap: 4px; font-size: 13px; }
  .lim .bar { height: 8px; border-radius: 4px; }
  .lim .bar i { background: var(--series-ret); transition: width 700ms var(--ease-out, ease); }
  .lim .bar i.full { background: var(--good); }
  .small { font-size: 11.5px; }
</style>
