<script lang="ts">
  // A +/- change with its percent. `goodWhenDown` for spending, where less is better.
  import { money } from "../lib/format";
  import { toneColor, toneWeight } from "../lib/tone";
  let { change, goodWhenDown = false, compact = true }: { change: { now: number; then: number; diff: number; pct: number | null }; goodWhenDown?: boolean; compact?: boolean } = $props();
  const up = $derived(change.diff > 0);
  const good = $derived(change.diff === 0 ? null : goodWhenDown ? !up : up);
  const pctText = $derived(change.pct == null ? "" : `${change.pct > 0 ? "+" : change.pct < 0 ? "−" : ""}${Math.abs(change.pct).toFixed(Math.abs(change.pct) < 10 ? 1 : 0)}%`);
</script>

<span class="delta num" class:good={good === true} class:bad={good === false} style:color={change.pct != null ? toneColor(change.pct, 40, !goodWhenDown) : undefined} style:font-weight={change.pct != null ? toneWeight(change.pct, 40) : undefined}>
  <span aria-hidden="true">{change.diff > 0 ? "▲" : change.diff < 0 ? "▼" : "•"}</span>
  {money(change.diff, { sign: true, compact })}{#if pctText}&nbsp;<span class="p">({pctText})</span>{/if}
</span>

<style>
  .delta { font-size: 12px; font-weight: 600; white-space: nowrap; color: var(--text-2); }
  .delta span[aria-hidden] { font-size: 9px; }
  .p { font-weight: 500; }
  .delta.good { color: var(--good); }
  .delta.bad { color: var(--bad); }
</style>
