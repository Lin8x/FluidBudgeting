<script lang="ts">
  // What changes if you move: pay after state tax, housing, everyday prices and sales tax,
  // applied to your own spending.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui } from "../lib/state.svelte";
  import { toneColor, toneWeight } from "../lib/tone";
  import Md from "../components/Md.svelte";

  let places = $state<any>(null);
  let from = $state("");
  let to = $state(ui.moveTo || "m:austin");
  let pay = $state<"same" | "local">("same");
  let salary = $state("");
  let r = $state<any>(null);
  ui.moveTo = "";

  $effect(() => {
    call("places").then((p) => (places = p));
  });
  $effect(() => {
    ui.rev;
    const s = Math.round(parseFloat(salary.replace(/[^0-9.]/g, "")) * 100);
    call("moving", { from, to, pay, ...(s > 0 ? { salary: s } : {}) }).then((x) => {
      r = x;
      if (!from && x?.from?.id) from = x.from.id;
    }, (err) => (r = { error: String(err?.message ?? err) }));
  });
  const perMonth = (v: number) => (v === 0 ? t("move.sameAsNow") : `${signed(v)} ${t("move.aMonth")}`);
  const stateOf = (id: string) => places?.cities?.find((c: any) => c.id === id)?.state ?? "";
  const citiesIn = (st: string) => (places?.cities ?? []).filter((c: any) => c.state === st);
  function setSide(key: string, id: string) {
    if (key === "from") from = id;
    else to = id;
  }
  // Picking a state jumps to its largest listed city; the city list then narrows the choice.
  async function pickState(key: string, st: string) {
    const r = await call<any>("moving", { from: key === "from" ? "st:" + st : from, to: key === "to" ? "st:" + st : to });
    setSide(key, key === "from" ? r.from.id : r.to.id);
  }
  const signed = (v: number) => (v === 0 ? "—" : (v > 0 ? "+" : "−") + money(Math.abs(v), { cents: false }));
  const facts = $derived(
    r?.from
      ? [
          { k: "move.price", a: r.from.price.toFixed(1), b: r.to.price.toFixed(1), d: r.to.price - r.from.price, scale: 15 },
          { k: "move.rent", a: money(r.from.rent, { cents: false }), b: money(r.to.rent, { cents: false }), d: (r.to.rent - r.from.rent) / 100, scale: 1200 },
          { k: "move.incomeTax", a: r.from.income_tax ? `${r.from.income_tax}%` : t("move.none"), b: r.to.income_tax ? `${r.to.income_tax}%` : t("move.none"), d: r.to.income_tax - r.from.income_tax, scale: 6 },
          { k: "move.salesTax", a: `${r.from.sales_tax}%`, b: `${r.to.sales_tax}%`, d: r.to.sales_tax - r.from.sales_tax, scale: 5 },
          { k: "move.propertyTax", a: `${r.from.property_tax}%`, b: `${r.to.property_tax}%`, d: r.to.property_tax - r.from.property_tax, scale: 1.2 },
        ]
      : [],
  );
  const leftScale = $derived(Math.max(20_000, Math.abs(r?.left?.now ?? 0) * 0.5));
</script>

<h1 class="sr-only">{t("nav.moving")}</h1>

<section class="card controls">
  <div class="grid cols-2">
    {#each [{ key: "from", label: t("move.from") }, { key: "to", label: t("move.to") }] as side (side.key)}
      {@const cur = side.key === "from" ? from : to}
      {@const st = stateOf(cur)}
      <fieldset class="place">
        <legend>{side.label}</legend>
        <div class="two">
          <label class="field"><span>{t("move.state")}</span>
            <select value={st} onchange={(e) => pickState(side.key, (e.currentTarget as HTMLSelectElement).value)}>
              {#if !st}<option value="">{t("prof.choose")}</option>{/if}
              {#each places?.states ?? [] as x (x.code)}<option value={x.code}>{x.name}</option>{/each}
            </select>
          </label>
          <label class="field"><span>{t("move.city")}</span>
            <select value={cur} onchange={(e) => setSide(side.key, (e.currentTarget as HTMLSelectElement).value)} disabled={!st}>
              {#each citiesIn(st) as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
            </select>
          </label>
        </div>
      </fieldset>
    {/each}
  </div>
  <div class="row wrap opts">
    <div class="seg" role="group" aria-label={t("move.payLabel")}>
      <button aria-pressed={pay === "same"} onclick={() => (pay = "same")}>{t("move.paySame")}</button>
      <button aria-pressed={pay === "local"} onclick={() => (pay = "local")}>{t("move.payLocal")}</button>
    </div>
    <label class="field inline"><span class="sr-only">{t("move.salary")}</span>
      <input type="text" inputmode="decimal" placeholder={t("move.salaryPh")} bind:value={salary} aria-label={t("move.salary")} />
    </label>
  </div>
</section>

{#if r?.error}
  <p class="empty">{t("move.unknown")}</p>
{:else if r}
  <section class="card">
    <Md text={r.headline} cls="mv-lead" />
    <div class="tiles">
      <div class="tile"><span class="gl">{t("move.takeHome")}</span><b class="num">{money(r.take_home.there, { cents: false })}</b>
        <span class="sub" style:color={toneColor(r.take_home.there - r.take_home.now, 50_000)}>{perMonth(r.take_home.there - r.take_home.now)}</span></div>
      <div class="tile"><span class="gl">{t("move.costs")}</span><b class="num">{money(r.costs.there, { cents: false })}</b>
        <span class="sub" style:color={toneColor(r.costs.there - r.costs.now, Math.max(1, r.costs.now * 0.25), false)}>{perMonth(r.costs.there - r.costs.now)}</span></div>
      <div class="tile" style:--tone={toneColor(r.left.change, leftScale)}><span class="gl">{t("move.left")}</span><b class="num">{money(r.left.there, { cents: false })}</b>
        <span class="sub" style:color={toneColor(r.left.change, leftScale)} style:font-weight={toneWeight(r.left.change, leftScale)}>{perMonth(r.left.change)}</span></div>
    </div>
    <p class="faint small">{r.basis === "yours" ? t("move.basisYours") : t("move.basisTypical")}{#if r.income.source === "none" && !salary} {t("move.noIncome")}{/if}</p>
  </section>

  <div class="grid cols-2">
    <section class="card">
      <header><h3>{t("move.monthly")}</h3></header>
      <div class="tscroll">
        <table class="t">
          <thead><tr><th>{t("move.category")}</th><th class="num">{t("move.now")}</th><th class="num">{t("move.there")}</th><th class="num">{t("move.change")}</th></tr></thead>
          <tbody>
            {#each r.rows as x (x.id)}
              <tr><td>{x.name}</td><td class="num">{money(x.now, { cents: false })}</td><td class="num">{money(x.there, { cents: false })}</td>
                <td class="num" style:color={toneColor(x.diff, Math.max(5_000, x.now * 0.3), false)} style:font-weight={toneWeight(x.diff, Math.max(5_000, x.now * 0.3))}>{signed(x.diff)}</td></tr>
            {/each}
            <tr class="total"><td>{t("move.totalCosts")}</td><td class="num">{money(r.costs.now, { cents: false })}</td><td class="num">{money(r.costs.there, { cents: false })}</td>
              <td class="num" style:color={toneColor(r.costs.there - r.costs.now, Math.max(1, r.costs.now * 0.25), false)}>{signed(r.costs.there - r.costs.now)}</td></tr>
            <tr><td>{t("move.takeHome")}</td><td class="num">{money(r.take_home.now, { cents: false })}</td><td class="num">{money(r.take_home.there, { cents: false })}</td>
              <td class="num" style:color={toneColor(r.take_home.there - r.take_home.now, 50_000)}>{signed(r.take_home.there - r.take_home.now)}</td></tr>
            <tr class="total"><td>{t("move.left")}</td><td class="num">{money(r.left.now, { cents: false })}</td><td class="num">{money(r.left.there, { cents: false })}</td>
              <td class="num" style:color={toneColor(r.left.change, leftScale)} style:font-weight={toneWeight(r.left.change, leftScale)}>{signed(r.left.change)}</td></tr>
          </tbody>
        </table>
      </div>
    </section>

    <section class="card">
      <header><h3>{t("move.why")}</h3></header>
      {#if r.why.length}
        <ul class="why">{#each r.why as w}<li><Md text={w} tag="span" /></li>{/each}</ul>
      {:else}<p class="muted">{t("move.same")}</p>{/if}
      <h4>{t("move.places")}</h4>
      <div class="tscroll">
        <table class="t">
          <thead><tr><th></th><th class="num">{r.from.name}</th><th class="num">{r.to.name}</th></tr></thead>
          <tbody>
            {#each facts as f (f.k)}
              <tr><td>{t(f.k)}</td><td class="num">{f.a}</td><td class="num" style:color={toneColor(f.d, f.scale, false)}>{f.b}</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  </div>
  <p class="faint small src">{t("move.sources")}</p>
{/if}

<style>
  .controls { display: grid; gap: 12px; margin-bottom: 16px; }
  .place { border: 0; padding: 0; margin: 0; min-width: 0; }
  .place legend { font-weight: 650; font-size: 13.5px; margin-bottom: 6px; padding: 0; }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.3fr); gap: 8px; }
  .two select { width: 100%; }
  .opts { gap: 12px; align-items: center; }
  .field.inline input { width: 220px; max-width: 100%; }
  :global(.mv-lead) { font-size: 17px; line-height: 1.5; margin: 0 0 14px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 12px; margin-bottom: 10px; }
  .tile { display: grid; gap: 2px; padding: 12px 14px 12px 16px; border-radius: 10px; background: var(--track); position: relative; overflow: hidden; }
  .tile::before { content: ""; position: absolute; inset: 0 auto 0 0; width: 4px; background: var(--tone, transparent); }
  .gl { font-size: 12.5px; color: var(--text-2); font-weight: 550; }
  .tile b { font-size: 22px; }
  .sub { font-size: 13px; }
  .grid.cols-2 { margin-top: 16px; }
  table.t { width: 100%; border-collapse: collapse; font-size: 14px; }
  .t th, .t td { padding: 8px 6px; border-bottom: 0.5px solid var(--line); text-align: left; }
  .t th { font-size: 12px; color: var(--text-2); font-weight: 600; }
  .t .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .t tr.total td { font-weight: 650; }
  .why { margin: 0 0 14px; padding-left: 18px; display: grid; gap: 8px; line-height: 1.5; }
  h4 { margin: 8px 0 4px; font-size: 13px; color: var(--text-2); }
  .src { margin-top: 12px; }
  :global(html[data-w="compact"]) .field.inline input { width: 100%; }
  :global(html[data-w="compact"]) .opts > * { flex: 1 1 100%; }
</style>
