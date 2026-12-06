<script lang="ts">
  // One-series line (or a band + line for forecasts), with a crosshair tooltip.
  import { money } from "../lib/format";

  type Pt = { x: string; y: number; lo?: number; hi?: number };
  let { points, height = 160, label, xfmt = (x: string) => x, band = false }: { points: Pt[]; height?: number; label: string; xfmt?: (x: string) => string; band?: boolean } = $props();

  let w = $state(600);
  let hover = $state<number | null>(null);
  const pad = { l: 8, r: 8, t: 10, b: 22 };

  const ys = $derived(points.flatMap((p) => [p.y, p.lo ?? p.y, p.hi ?? p.y]));
  const min = $derived(Math.min(...ys, 0) < 0 ? Math.min(...ys) : Math.min(...ys) * 0.96);
  const max = $derived(Math.max(...ys, 1) * 1.02);
  const X = (i: number) => pad.l + (i * (w - pad.l - pad.r)) / Math.max(points.length - 1, 1);
  const Y = (v: number) => pad.t + (1 - (v - min) / (max - min || 1)) * (height - pad.t - pad.b);
  const line = $derived(points.map((p, i) => `${i ? "L" : "M"}${X(i).toFixed(1)},${Y(p.y).toFixed(1)}`).join(""));
  const area = $derived(
    band
      ? points.map((p, i) => `${i ? "L" : "M"}${X(i)},${Y(p.hi ?? p.y)}`).join("") + points.slice().reverse().map((p, j) => `L${X(points.length - 1 - j)},${Y(p.lo ?? p.y)}`).join("") + "Z"
      : `${line}L${X(points.length - 1)},${height - pad.b}L${X(0)},${height - pad.b}Z`,
  );
  const ticks = $derived(points.length <= 1 ? [] : [0, Math.floor((points.length - 1) / 2), points.length - 1]);

  function move(e: PointerEvent) {
    const r = (e.currentTarget as SVGElement).getBoundingClientRect();
    const i = Math.round(((e.clientX - r.left - pad.l) / (w - pad.l - pad.r)) * (points.length - 1));
    hover = Math.max(0, Math.min(points.length - 1, i));
  }
</script>

<div class="lc" bind:clientWidth={w}>
  {#if points.length > 1}
    <svg width={w} {height} role="img" aria-label={label} onpointermove={move} onpointerleave={() => (hover = null)}>
      {#each [0.25, 0.5, 0.75] as g}
        <line x1={pad.l} x2={w - pad.r} y1={pad.t + g * (height - pad.t - pad.b)} y2={pad.t + g * (height - pad.t - pad.b)} stroke="var(--grid)" />
      {/each}
      <path d={area} fill="var(--series-1)" opacity={band ? 0.16 : 0.1} />
      {#key line}<path class="ln" d={line} pathLength="1" fill="none" stroke="var(--series-1)" stroke-width="2" stroke-linejoin="round" />{/key}
      {#each ticks as i}
        <text x={X(i)} y={height - 6} font-size="11" fill="var(--text-3)" text-anchor={i === 0 ? "start" : i === points.length - 1 ? "end" : "middle"}>{xfmt(points[i].x)}</text>
      {/each}
      {#if hover !== null}
        <line x1={X(hover)} x2={X(hover)} y1={pad.t} y2={height - pad.b} stroke="var(--line-strong)" />
        <circle cx={X(hover)} cy={Y(points[hover].y)} r="4.5" fill="var(--series-1)" stroke="var(--card)" stroke-width="2" />
      {/if}
    </svg>
    {#if hover !== null}
      {@const p = points[hover]}
      <div class="t" style:left="{Math.min(Math.max(X(hover) - 70, 0), w - 150)}px">
        <div class="faint">{xfmt(p.x)}</div>
        <strong class="num">{money(p.y, { cents: false })}</strong>
        {#if band && p.lo !== undefined}<div class="faint num">{money(p.lo, { compact: true })} – {money(p.hi ?? p.y, { compact: true })}</div>{/if}
      </div>
    {/if}
  {:else}
    <div class="empty" style:height="{height}px">Not enough history yet</div>
  {/if}
</div>

<style>
  .lc { position: relative; width: 100%; }
  svg { display: block; touch-action: pan-y; }
  .ln { stroke-dasharray: 1; stroke-dashoffset: 1; animation: draw 1100ms var(--ease-out) forwards; }
  @media (prefers-reduced-motion: reduce) { .ln { stroke-dashoffset: 0; } }
  .t { position: absolute; top: 0; width: 150px; pointer-events: none; background: var(--window); border: 0.5px solid var(--line-strong); border-radius: 8px; box-shadow: var(--shadow); padding: 5px 8px; font-size: 12px; }
</style>
