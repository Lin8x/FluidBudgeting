<script lang="ts">
  // A section's icon: a white glyph on a small colored tile. One color per section, everywhere.
  import Icon from "./Icon.svelte";
  import type { TileColor } from "../lib/tiles";
  let { name, color, size = 26 }: { name: string; color: TileColor; size?: number } = $props();
</script>

<span class="tile {color}" style:width="{size}px" style:height="{size}px" style:border-radius="{size * 0.24}px" aria-hidden="true"><Icon {name} size={Math.round(size * 0.62)} /></span>

<style>
  .tile { display: inline-grid; place-items: center; flex: none; color: #fff; background: linear-gradient(var(--a), var(--b)); box-shadow: inset 0 1px 0 rgba(255, 255, 255, .45), 0 1px 2px rgba(7, 18, 43, .28); }
  .tile :global(svg) { color: #fff; filter: drop-shadow(0 .5px .5px rgba(0, 0, 0, .25)); }
  .blue { --a: #4da6fb; --b: #0a62e0; }
  .green { --a: #46c871; --b: #12883f; }
  .teal { --a: #2fc4b4; --b: #067c78; }
  .orange { --a: #fba63c; --b: #dd6508; }
  .red { --a: #fb7767; --b: #d62b2b; }
  .purple { --a: #a285fb; --b: #6a3fe0; }
  .pink { --a: #fb82b1; --b: #d62f72; }
  .indigo { --a: #7d8cf8; --b: #3d46d4; }
  .gray { --a: #98a1af; --b: #636c7a; }
  .graphite { --a: #6d7787; --b: #2b313c; }
</style>
