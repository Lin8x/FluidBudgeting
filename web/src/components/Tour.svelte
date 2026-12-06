<script lang="ts">
  // A short guided tour after onboarding: a spotlight moves over each section of the real app
  // with a note beside it. Arrow keys move, Escape ends it. Targets are marked with data-tour.
  import { onMount, tick } from "svelte";
  import { t } from "../lib/i18n";
  import { ui, toast } from "../lib/state.svelte";

  const STOPS = ["home", "activity", "plan", "wealth", "insights", "sync"];
  let k = $state(0);
  let spot = $state({ x: 0, y: 0, w: 0, h: 0 });
  let pos = $state({ x: 0, y: 0 });
  let card = $state<HTMLElement>();
  let next = $state<HTMLButtonElement>();

  // The visible element for a stop: the sidebar on wide screens, the tab bar on phones.
  function target(id: string): HTMLElement | null {
    return [...document.querySelectorAll<HTMLElement>(`[data-tour="${id}"]`)].find((e) => e.offsetParent !== null && e.getBoundingClientRect().width > 0) ?? null;
  }
  const stops = $derived(STOPS.filter((s) => target(s)));
  async function place() {
    const el = target(stops[k]);
    if (!el) return;
    const r = el.getBoundingClientRect();
    spot = { x: r.left - 4, y: r.top - 4, w: r.width + 8, h: r.height + 8 };
    await tick();
    const cw = card?.offsetWidth ?? 280, ch = card?.offsetHeight ?? 140, W = innerWidth, H = innerHeight;
    if (W > 760 && r.left < 240) pos = { x: r.right + 18, y: Math.max(10, Math.min(H - ch - 10, r.top - 10)) };
    else pos = { x: Math.max(14, Math.min(W - cw - 14, r.left + r.width / 2 - cw / 2)), y: r.bottom + 14 + ch < H ? r.bottom + 14 : r.top - ch - 14 };
    next?.focus({ preventScroll: true });
  }
  function go(d: number) {
    if (k + d >= stops.length) return end();
    k = Math.max(0, k + d);
    place();
  }
  function end() {
    ui.tour = false;
    toast(t("tour.welcome"));
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowRight") { e.preventDefault(); go(1); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); go(-1); }
    else if (e.key === "Escape") { e.preventDefault(); end(); }
  }
  onMount(() => {
    setTimeout(place, 60);
  });
</script>

<svelte:window onkeydown={keys} onresize={place} />

{#if stops.length}
  <div class="veil" aria-hidden="true"></div>
  <div class="spot" aria-hidden="true" style:left="{spot.x}px" style:top="{spot.y}px" style:width="{spot.w}px" style:height="{spot.h}px"></div>
  <div class="coach" role="dialog" aria-modal="true" aria-labelledby="tour-title" bind:this={card} style:left="{pos.x}px" style:top="{pos.y}px">
    <h2 id="tour-title">{t("tour." + stops[k])}</h2>
    <p class="muted">{t("tour." + stops[k] + "Text")}</p>
    <div class="row">
      <span class="dots" aria-label={t("ob.stepOf", { n: k + 1, total: stops.length })}>{#each stops as s, j (s)}<i class:on={j === k}></i>{/each}</span>
      <span class="spacer"></span>
      {#if k}<button class="btn" onclick={() => go(-1)}>{t("back")}</button>{:else}<button class="btn plain" onclick={end}>{t("tour.skip")}</button>{/if}
      <button class="btn primary" bind:this={next} onclick={() => go(1)}>{k === stops.length - 1 ? t("tour.done") : t("ob.next")}</button>
    </div>
  </div>
{/if}

<style>
  .veil { position: fixed; inset: 0; z-index: 70; }
  .spot { position: fixed; z-index: 71; border-radius: 10px; pointer-events: none; box-shadow: 0 0 0 3px var(--accent), 0 0 0 9999px rgba(10, 14, 22, 0.55); transition: all var(--t-slow) var(--ease-out); }
  .coach { position: fixed; z-index: 72; width: min(290px, calc(100vw - 28px)); padding: 16px; border-radius: 14px; background: var(--window); box-shadow: var(--lift); display: grid; gap: 8px; transition: left var(--t-slow) var(--ease-out), top var(--t-slow) var(--ease-out); animation: rise var(--t-slow) var(--ease-out) both; }
  h2 { font-size: 16px; }
  p { margin: 0; font-size: 13.5px; }
  .dots { display: flex; gap: 4px; }
  .dots i { width: 6px; height: 6px; border-radius: 3px; background: var(--track); transition: width var(--t-base), background var(--t-base); }
  .dots i.on { width: 16px; background: var(--accent); }
</style>
