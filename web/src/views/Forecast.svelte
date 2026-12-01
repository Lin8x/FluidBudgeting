<script lang="ts">
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui } from "../lib/state.svelte";
  import LineChart from "../components/LineChart.svelte";
  import Expand from "../components/Expand.svelte";

  let years = $state(20);
  let f = $state<any>(null);
  $effect(() => {
    ui.rev;
    call("forecast", { years }).then((r) => (f = r));
  });
  const pts = $derived(f ? f.points.map((p: any) => ({ x: String(new Date().getFullYear() + p.year), y: p.expected, lo: p.low, hi: p.high })) : []);
  const milestones = $derived(f ? f.points.filter((p: any) => [1, 5, 10, 20, 30].includes(p.year) && p.year <= years) : []);
</script>

<header class="vh">
  <h1>{t("nav.forecast")}</h1>
  <div class="seg" role="group" aria-label={t("horizon")}>
    {#each [5, 10, 20, 30] as y}<button aria-pressed={years === y} onclick={() => (years = y)}>{t("years", { n: y })}</button>{/each}
  </div>
</header>

{#if f}
  <section class="card">
    <header><h3>{t("predictedNetWorth")}</h3><span class="faint">{t("bandNote")}</span></header>
    <div class="hero num">{money(f.points[f.points.length - 1].expected, { compact: true })}</div>
    <p class="muted">{t("inYears", { n: years })} · {t("range", { lo: money(f.points[f.points.length - 1].low, { compact: true }), hi: money(f.points[f.points.length - 1].high, { compact: true }) })}</p>
    <Expand title={t("predictedNetWorth")}>{#snippet children(big)}<LineChart points={pts} band label={t("predictedNetWorth")} height={big ? 440 : 220} />{/snippet}</Expand>
  </section>
  <div class="grid cols-2 below">
    <section class="card">
      <header><h3>{t("milestones")}</h3></header>
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("year")}</th><th class="r">{t("conservative")}</th><th class="r">{t("expected")}</th><th class="r">{t("optimistic")}</th></tr></thead>
        <tbody>{#each milestones as m}<tr><td>{new Date().getFullYear() + m.year}</td><td class="r">{money(m.low, { compact: true })}</td><td class="r"><strong>{money(m.expected, { compact: true })}</strong></td><td class="r">{money(m.high, { compact: true })}</td></tr>{/each}</tbody>
      </table></div>
    </section>
    <section class="card">
      <header><h3>{t("assumptions")}</h3></header>
      <p>{t("savingsRate", { amount: money(f.monthly_savings) })}</p>
      <p class="muted">{t("assumptionsText")}</p>
      <button class="btn" onclick={() => (ui.view = "accounts")}>{t("editRates")}</button>
    </section>
  </div>
{/if}

<style>
  .below { margin-top: 14px; }
  p { margin: 6px 0; }
</style>
