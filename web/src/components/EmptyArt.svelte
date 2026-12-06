<script lang="ts">
  // Small drawings for empty states, in the app's own colours. Decorative only.
  let { kind = "receipt" }: { kind?: "receipt" | "chart" | "target" | "cards" | "coins" } = $props();
</script>

<svg class="art" viewBox="0 0 120 84" aria-hidden="true">
  <ellipse cx="60" cy="78" rx="42" ry="5" fill="var(--track)" />
  {#if kind === "receipt"}
    <path d="M38 10h44v62l-5-4-6 4-6-4-6 4-6-4-6 4-5-4-4 4z" fill="var(--card)" stroke="var(--line-strong)" />
    <path d="M46 24h28M46 34h20M46 44h24" stroke="var(--series-1)" stroke-width="3" stroke-linecap="round" opacity=".6" />
    <circle cx="88" cy="22" r="10" fill="var(--accent-soft)" /><path d="M88 17v10M83 22h10" stroke="var(--accent)" stroke-width="2.4" stroke-linecap="round" />
  {:else if kind === "chart"}
    <rect x="18" y="12" width="84" height="58" rx="10" fill="var(--card)" stroke="var(--line-strong)" />
    <path d="M28 56c10-2 14-14 24-16s14 6 22 2 12-14 18-18" fill="none" stroke="var(--series-3)" stroke-width="3" stroke-linecap="round" stroke-dasharray="4 5" />
  {:else if kind === "target"}
    <circle cx="60" cy="40" r="30" fill="var(--card)" stroke="var(--line-strong)" />
    <circle cx="60" cy="40" r="19" fill="none" stroke="var(--series-2)" stroke-width="3" opacity=".5" /><circle cx="60" cy="40" r="7" fill="var(--series-2)" />
    <path d="M60 40 88 14M82 12l6 2 2 6" stroke="var(--text-2)" stroke-width="2.4" stroke-linecap="round" fill="none" />
  {:else if kind === "cards"}
    <rect x="26" y="20" width="60" height="38" rx="7" fill="var(--series-3)" opacity=".35" transform="rotate(-8 56 39)" />
    <rect x="34" y="26" width="60" height="38" rx="7" fill="var(--card)" stroke="var(--line-strong)" />
    <rect x="34" y="34" width="60" height="7" fill="var(--series-1)" opacity=".5" /><path d="M42 54h14" stroke="var(--text-3)" stroke-width="3" stroke-linecap="round" />
  {:else}
    <ellipse cx="50" cy="62" rx="22" ry="7" fill="var(--series-3)" opacity=".5" /><ellipse cx="50" cy="54" rx="22" ry="7" fill="var(--series-3)" opacity=".7" />
    <ellipse cx="50" cy="46" rx="22" ry="7" fill="var(--series-3)" /><circle cx="84" cy="34" r="14" fill="var(--card)" stroke="var(--line-strong)" />
    <path d="M84 27v14M80 30.5c0-1.5 1.8-2 4-2s4 .8 4 2.3-1.8 2-4 2.2-4 .9-4 2.4 1.8 2.1 4 2.1 4-.6 4-2" fill="none" stroke="var(--good)" stroke-width="1.8" stroke-linecap="round" />
  {/if}
</svg>

<style>
  .art { display: block; width: 120px; height: 84px; margin: 0 auto 6px; animation: rise var(--t-slow) var(--ease-out) both; }
</style>
