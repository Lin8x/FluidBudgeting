<script lang="ts">
  // Ranked horizontal bars (magnitude), one hue. Clicking a row selects it.
  import { money, pct } from "../lib/format";
  let { items, total, onpick }: { items: { id: string; name: string; amount: number; count?: number; color?: string }[]; total: number; onpick?: (id: string) => void } = $props();
  const max = $derived(Math.max(1, ...items.map((i) => i.amount)));
</script>

<ul class="list">
  {#each items as it (it.id)}
    <li>
      <button class="rowbtn" onclick={() => onpick?.(it.id)} disabled={!onpick}>
        <span class="dot" style:background={it.color || "var(--series-1)"}></span>
        <span class="grow">
          <span class="row"><span class="title">{it.name}</span><span class="spacer"></span><span class="num">{money(it.amount)}</span></span>
          <span class="bar" title={pct(it.amount / Math.max(total, 1))}><i style:width="{(it.amount / max) * 100}%"></i></span>
        </span>
        <span class="faint num share">{pct(it.amount / Math.max(total, 1))}</span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .rowbtn { all: unset; display: flex; align-items: center; gap: 10px; width: 100%; cursor: default; }
  .rowbtn:focus-visible { outline: 2px solid var(--accent); border-radius: 6px; }
  .grow { display: grid; gap: 5px; }
  .share { width: 38px; text-align: right; font-size: 11.5px; }
</style>
