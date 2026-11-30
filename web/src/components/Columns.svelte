<script lang="ts">
  // Grouped monthly columns: spent vs. income. Two series, legend + hover tooltip.
  import { money, monthName } from "../lib/format";
  import { t } from "../lib/i18n";
  let { data, height = 170 }: { data: { month: string; spent: number; income: number }[]; height?: number } = $props();
  let w = $state(500);
  let hover = $state<number | null>(null);
  const max = $derived(Math.max(1, ...data.flatMap((d) => [d.spent, d.income])));
  const slot = $derived((w - 8) / Math.max(data.length, 1));
  const bw = $derived(Math.max(4, Math.min(18, slot / 3)));
  const H = (v: number) => (Math.max(0, v) / max) * (height - 26);
</script>

<div class="legend row"><span class="key" style:background="var(--series-1)"></span>{t("spent")}<span class="key" style:background="var(--series-2)"></span>{t("income")}</div>
<div class="cols" bind:clientWidth={w}>
  <svg width={w} {height} role="img" aria-label={t("chart.monthly")}>
    {#each data as d, i}
      {@const cx = 4 + slot * i + slot / 2}
      <g onpointerenter={() => (hover = i)} onpointerleave={() => (hover = null)} role="presentation">
        <rect x={cx - slot / 2} y="0" width={slot} height={height} fill="transparent" />
        <rect x={cx - bw - 1} y={height - 20 - H(d.spent)} width={bw} height={H(d.spent)} rx="3" fill="var(--series-1)" />
        <rect x={cx + 1} y={height - 20 - H(d.income)} width={bw} height={H(d.income)} rx="3" fill="var(--series-2)" />
        <text x={cx} y={height - 5} font-size="11" text-anchor="middle" fill="var(--text-3)">{monthName(d.month)}</text>
      </g>
    {/each}
  </svg>
  {#if hover !== null}
    {@const d = data[hover]}
    <div class="t" style:left="{Math.min(Math.max(4 + slot * hover + slot / 2 - 70, 0), w - 150)}px">
      <div class="faint">{monthName(d.month)}</div>
      <div class="num">{t("spent")}: <strong>{money(d.spent)}</strong></div>
      <div class="num">{t("income")}: <strong>{money(d.income)}</strong></div>
    </div>
  {/if}
</div>

<style>
  .cols { position: relative; }
  svg { display: block; }
  .legend { font-size: 12px; color: var(--text-2); margin-bottom: 6px; gap: 6px; }
  .key { width: 10px; height: 10px; border-radius: 3px; display: inline-block; margin-left: 8px; }
  .key:first-child { margin-left: 0; }
  .t { position: absolute; top: 0; width: 150px; pointer-events: none; background: var(--window); border: 0.5px solid var(--line-strong); border-radius: 8px; box-shadow: var(--shadow); padding: 5px 8px; font-size: 12px; }
</style>
