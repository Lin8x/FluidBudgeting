<script lang="ts">
  // One stacked bar of what you own, split by account type, tax treatment or access.
  import { money } from "../lib/format";
  import { LENS_KEYS, lensColor, lensName } from "../lib/acct";

  let { slices, lens = "type", showPct = true, hl = $bindable("") }: { slices: { key: string; value: number }[]; lens?: string; showPct?: boolean; hl?: string } = $props();
  const parts = $derived((LENS_KEYS[lens] ?? []).map((k) => slices.find((s) => s.key === k)).filter((s): s is { key: string; value: number } => !!s && s.value > 0));
  const total = $derived(parts.reduce((s, p) => s + p.value, 0));
  let ready = $state(false);
  $effect(() => {
    const id = requestAnimationFrame(() => (ready = true));
    return () => cancelAnimationFrame(id);
  });
</script>

{#if total > 0}
  <div class="tb" role="img" aria-label={parts.map((p) => `${lensName(lens, p.key)} ${money(p.value, { cents: false })}`).join(", ")}>
    {#each parts as p (p.key)}
      <i role="presentation" class:hl={hl === p.key} style:background={lensColor(lens, p.key)} style:width="{ready ? (p.value / total) * 100 : 0}%" title="{lensName(lens, p.key)}: {money(p.value, { cents: false })}" onpointerenter={() => (hl = p.key)} onpointerleave={() => (hl = "")}></i>
    {/each}
  </div>
  <div class="lg">
    {#each parts as p (p.key)}
      <span role="presentation" onpointerenter={() => (hl = p.key)} onpointerleave={() => (hl = "")}><i style:background={lensColor(lens, p.key)}></i>{lensName(lens, p.key)} <b class="num">{money(p.value, { cents: false })}</b>{#if showPct}<span class="faint">{Math.round((p.value / total) * 100)}%</span>{/if}</span>
    {/each}
  </div>
{/if}

<style>
  .tb { display: flex; height: 26px; border-radius: 7px; overflow: hidden; gap: 2px; background: var(--track); }
  .tb i { height: 100%; transition: width 700ms var(--ease-out, ease), filter 120ms; }
  .tb i.hl { filter: brightness(1.12) saturate(1.1); }
  .lg { display: flex; flex-wrap: wrap; gap: 4px 16px; font-size: 12.5px; color: var(--text-2); margin-top: 8px; }
  .lg span { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; }
  .lg i { width: 9px; height: 9px; border-radius: 3px; display: inline-block; }
  .lg b { color: var(--text); font-weight: 600; }
  @media (prefers-reduced-motion: reduce) { .tb i { transition: none; } }
</style>
