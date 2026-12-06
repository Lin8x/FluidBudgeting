<script lang="ts">
  import { call } from "../lib/core";
  import { money, day, today, addDays } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import BarList from "../components/BarList.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";

  type Period = "month" | "last" | "3m" | "ytd" | "12m";
  let period = $state<Period>("month");
  let s = $state<any>(null);
  let cats = $state<any[]>([]);
  let pickedCat = $state("");
  let allCats = $state(false);
  let allVendors = $state(false);

  function range(p: Period): [string, string] {
    const td = today();
    const first = td.slice(0, 8) + "01";
    switch (p) {
      case "month": return [first, td];
      case "last": { const lf = new Date(first + "T12:00"); lf.setMonth(lf.getMonth() - 1); const f = lf.toISOString().slice(0, 10); return [f, addDays(first, -1)]; }
      case "3m": return [addDays(td, -91), td];
      case "ytd": return [td.slice(0, 5) + "01-01", td];
      case "12m": return [addDays(td, -365), td];
    }
  }

  $effect(() => {
    ui.rev;
    const [from, to] = range(period);
    call("spending", { from, to, top: 25 }).then((r) => (s = r));
    call("list", { kind: "category" }).then((c) => (cats = c.sort((a: any, b: any) => a.name.localeCompare(b.name))));
  });

  const vendors = $derived(s ? s.by_vendor.filter((v: any) => !pickedCat || v.category === pickedCat) : []);

  async function move(vendor: string, category: string, name: string) {
    await call("move_vendor", { vendor, category });
    toast(t("movedVendor", { vendor: name, category: cats.find((c) => c.id === category)?.name ?? category }));
    refresh();
  }
</script>

<header class="vh">
  <h1>{t("nav.spending")}</h1>
  <div class="seg" role="group" aria-label={t("period")}>
    {#each ["month", "last", "3m", "ytd", "12m"] as p}
      <button aria-pressed={period === p} onclick={() => (period = p as Period)}>{t("period." + p)}</button>
    {/each}
  </div>
</header>

{#if s}
  <div class="grid cols-3 kpis">
    <div class="card kpi"><span class="label">{t("spent")}</span><span class="value num">{money(s.spent)}</span></div>
    <div class="card kpi"><span class="label">{t("income")}</span><span class="value num good">{money(s.income)}</span></div>
    <div class="card kpi"><span class="label">{t("net")}</span><span class="value num {s.net < 0 ? 'bad' : ''}">{money(s.net, { sign: true })}</span></div>
  </div>
  <div class="grid cols-2">
    <section class="card" aria-labelledby="bycat">
      <header><h3 id="bycat">{t("byCategory")}</h3>{#if pickedCat}<button class="btn plain" onclick={() => (pickedCat = "")}>{t("showAll")}</button>{/if}</header>
      {#if s.by_category.length}
        <BarList items={allCats ? s.by_category : s.by_category.slice(0, 8)} total={s.spent} onpick={(id) => (pickedCat = pickedCat === id ? "" : id)} />
        {#if s.by_category.length > 8}<button class="btn plain more" onclick={() => (allCats = !allCats)}>{allCats ? t("showLess") : t("showMore", { n: s.by_category.length - 8 })}</button>{/if}
      {:else}<div class="empty"><EmptyArt kind="receipt" /><p>{t("noSpending")}</p></div>{/if}
    </section>
    <section class="card" aria-labelledby="byv">
      <header><h3 id="byv">{t("byVendor")}</h3><span class="faint">{t("moveHint")}</span></header>
      <ul class="list">
        {#each allVendors ? vendors : vendors.slice(0, 10) as v (v.id)}
          <li>
            <span class="grow"><div class="title">{v.name}</div><div class="sub">{t("payments", { n: v.count })}</div></span>
            <label class="sr-only" for="mv-{v.id}">{t("categoryFor", { vendor: v.name })}</label>
            <select class="quiet" id="mv-{v.id}" value={v.category} onchange={(e) => move(v.id, (e.currentTarget as HTMLSelectElement).value, v.name)}>
              {#each cats as c}<option value={c.id}>{c.name}</option>{/each}
            </select>
            <strong class="num amt">{money(v.amount)}</strong>
          </li>
        {/each}
      </ul>
      {#if vendors.length > 10}<button class="btn plain more" onclick={() => (allVendors = !allVendors)}>{allVendors ? t("showLess") : t("showMore", { n: vendors.length - 10 })}</button>{/if}
    </section>
    <section class="card span2" aria-labelledby="bigp">
      <header><h3 id="bigp">{t("biggestPayments")}</h3></header>
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("date")}</th><th>{t("vendor")}</th><th>{t("category")}</th><th class="r">{t("amount")}</th></tr></thead>
        <tbody>
          {#each s.biggest as b}
            <tr><td>{day(b.date)}</td><td>{b.vendor_name || b.payee}</td><td>{cats.find((c) => c.id === b.category_final)?.name ?? b.category_final}</td><td class="r">{money(b.amount)}</td></tr>
          {/each}
        </tbody>
      </table></div>
    </section>
  </div>
{/if}

<style>
  .kpis { margin-bottom: 14px; }
  .span2 { grid-column: 1 / -1; }
  select { max-width: 150px; }
  select.quiet { border-color: transparent; background: transparent; color: var(--text-2); text-align: right; }
  select.quiet:hover, select.quiet:focus { border-color: var(--line-strong); background: var(--card); }
  .more { margin-top: 8px; }
  .amt { width: 90px; text-align: right; }
</style>
