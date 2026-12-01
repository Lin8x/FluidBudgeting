<script lang="ts">
  // Running total of spending, this period vs the comparison period. One axis, two series:
  // the current period is the solid blue line, the earlier one a dashed gray line.
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  type P = { i: number; date: string; spent: number; total: number };
  let { now, then, height = 200, big = false, nowLabel, thenLabel }: { now: P[]; then: P[]; height?: number; big?: boolean; nowLabel: string; thenLabel: string } = $props();

  let w = $state(600);
  let hover = $state<number | null>(null);
  const H = $derived(big ? 420 : height);
  const pad = $derived({ l: 52, r: big ? 90 : 70, t: 14, b: 26 });
  const n = $derived(Math.max(now.length, then.length, 2));
  const max = $derived(Math.max(1, ...now.map((p) => p.total), ...then.map((p) => p.total)) * 1.08);
  const X = (i: number) => pad.l + ((i - 1) * (w - pad.l - pad.r)) / (n - 1);
  const Y = (v: number) => pad.t + (1 - v / max) * (H - pad.t - pad.b);
  const path = (s: P[]) => s.map((p, k) => `${k ? "L" : "M"}${X(p.i).toFixed(1)},${Y(p.total).toFixed(1)}`).join("");
  const area = $derived(now.length ? `${path(now)}L${X(now[now.length - 1].i)},${Y(0)}L${X(1)},${Y(0)}Z` : "");
  const yTicks = $derived([0, 0.5, 1].map((f) => (max / 1.08) * f));
  const xTicks = $derived([1, Math.ceil(n / 2), n]);

  function move(e: PointerEvent) {
    const r = (e.currentTarget as SVGElement).getBoundingClientRect();
    const i = Math.round(((e.clientX - r.left - pad.l) / (w - pad.l - pad.r)) * (n - 1)) + 1;
    hover = Math.max(1, Math.min(n, i));
  }
  function key(e: KeyboardEvent) {
    if (e.key === "ArrowRight") hover = Math.min(n, (hover ?? 0) + 1);
    else if (e.key === "ArrowLeft") hover = Math.max(1, (hover ?? 2) - 1);
    else return;
    e.preventDefault();
  }
  const lastNow = $derived(now[now.length - 1]);
  const lastThen = $derived(then[then.length - 1]);
</script>

<div class="pc" bind:clientWidth={w}>
  <div class="legend">
    <span><b class="k now"></b>{nowLabel}</span>
    <span><b class="k then"></b>{thenLabel}</span>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <svg width={w} height={H} role="img" tabindex="0" aria-label={t("chart.paceLabel", { now: nowLabel, then: thenLabel })} onpointermove={move} onpointerleave={() => (hover = null)} onkeydown={key} onblur={() => (hover = null)}>
    {#each yTicks as v}
      <line x1={pad.l} x2={w - pad.r} y1={Y(v)} y2={Y(v)} stroke="var(--grid)" />
      <text x={pad.l - 8} y={Y(v) + 4} font-size="11" fill="var(--text-3)" text-anchor="end">{money(v, { compact: true, cents: false })}</text>
    {/each}
    {#each xTicks as i}
      <text x={X(i)} y={H - 6} font-size="11" fill="var(--text-3)" text-anchor={i === 1 ? "start" : i === n ? "end" : "middle"}>{t("chart.day", { n: i })}</text>
    {/each}
    <path d={path(then)} fill="none" stroke="var(--text-3)" stroke-width="2" stroke-dasharray="5 4" stroke-linejoin="round" />
    <path d={area} fill="var(--series-1)" opacity="0.10" />
    <path d={path(now)} fill="none" stroke="var(--series-1)" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round" />
    {#if lastNow}
      <circle cx={X(lastNow.i)} cy={Y(lastNow.total)} r="5" fill="var(--series-1)" stroke="var(--card)" stroke-width="2" />
      <text x={X(lastNow.i) + 9} y={Y(lastNow.total) + 4} font-size="12" font-weight="650" fill="var(--text)">{money(lastNow.total, { compact: true, cents: false })}</text>
    {/if}
    {#if lastThen && (!lastNow || Math.abs(Y(lastThen.total) - Y(lastNow.total)) > 16 || Math.abs(X(lastThen.i) - X(lastNow.i)) > 60)}
      <text x={X(lastThen.i) + 6} y={Y(lastThen.total) + 4} font-size="11" fill="var(--text-2)">{money(lastThen.total, { compact: true, cents: false })}</text>
    {/if}
    {#if hover !== null}
      {@const a = now.find((p) => p.i === hover)}
      {@const b = then.find((p) => p.i === hover)}
      <line x1={X(hover)} x2={X(hover)} y1={pad.t} y2={H - pad.b} stroke="var(--line-strong)" />
      {#if b}<circle cx={X(hover)} cy={Y(b.total)} r="4" fill="var(--text-3)" stroke="var(--card)" stroke-width="2" />{/if}
      {#if a}<circle cx={X(hover)} cy={Y(a.total)} r="5" fill="var(--series-1)" stroke="var(--card)" stroke-width="2" />{/if}
    {/if}
  </svg>
  {#if hover !== null}
    {@const a = now.find((p) => p.i === hover)}
    {@const b = then.find((p) => p.i === hover)}
    <div class="tip" style:left="{Math.min(Math.max(X(hover) + 12, 0), w - 200)}px" role="status">
      <div class="faint">{t("chart.day", { n: hover })}</div>
      {#if a}<div class="row"><b class="k now"></b><span class="grow">{day(a.date)}</span><strong class="num">{money(a.total, { cents: false })}</strong></div>{/if}
      {#if b}<div class="row"><b class="k then"></b><span class="grow">{day(b.date)}</span><span class="num">{money(b.total, { cents: false })}</span></div>{/if}
      {#if a && b}
        {@const diff = a.total - b.total}
        <div class="diff {diff > 0 ? 'bad' : 'good'}">{diff > 0 ? t("chart.ahead", { amount: money(diff, { cents: false }) }) : t("chart.behind", { amount: money(-diff, { cents: false }) })}</div>
      {/if}
      {#if a?.spent}<div class="faint">{t("chart.spentThatDay", { amount: money(a.spent, { cents: false }) })}</div>{/if}
    </div>
  {/if}
  {#if big}
    <details class="table">
      <summary>{t("chart.showTable")}</summary>
      <div class="tscroll"><table class="data">
        <thead><tr><th>{t("chart.dayCol")}</th><th class="r">{nowLabel}</th><th class="r">{thenLabel}</th></tr></thead>
        <tbody>{#each Array.from({ length: n }, (_, k) => k + 1) as i}<tr><td>{i}</td><td class="r">{now.find((p) => p.i === i) ? money(now.find((p) => p.i === i)!.total, { cents: false }) : ""}</td><td class="r">{then.find((p) => p.i === i) ? money(then.find((p) => p.i === i)!.total, { cents: false }) : ""}</td></tr>{/each}</tbody>
      </table></div>
    </details>
  {/if}
</div>

<style>
  .pc { position: relative; width: 100%; }
  svg { display: block; touch-action: pan-y; outline: none; }
  svg:focus-visible { outline: 2px solid var(--accent); border-radius: 6px; }
  .legend { display: flex; gap: 16px; font-size: 12px; color: var(--text-2); margin-bottom: 4px; }
  .k { display: inline-block; width: 14px; height: 0; border-top: 2.5px solid var(--series-1); margin-right: 6px; vertical-align: middle; }
  .k.then { border-top: 2px dashed var(--text-3); }
  .tip { position: absolute; top: 24px; width: 190px; pointer-events: none; background: var(--window); border: 0.5px solid var(--line-strong); border-radius: 10px; box-shadow: 0 8px 24px rgba(0,0,0,.12); padding: 8px 10px; font-size: 12px; display: grid; gap: 3px; }
  .tip .row { gap: 6px; }
  .tip .grow { flex: 1; color: var(--text-2); }
  .diff { font-weight: 600; }
  .table { margin-top: 12px; }
  .table summary { cursor: pointer; color: var(--accent); }
  .table table { margin-top: 8px; }
</style>
