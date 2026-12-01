<script lang="ts">
  // Sentences from the core with **bold** numbers. Escaped first, so nothing in a payee name
  // can inject markup; amounts are masked when "Hide amounts" is on.
  import { ui } from "../lib/state.svelte";
  let { text = "", tag = "p", cls = "" }: { text?: string; tag?: string; cls?: string } = $props();
  const html = $derived.by(() => {
    let s = (text ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
    if (ui.hideAmounts) s = s.replace(/[−-]?\$[\d,]+(\.\d+)?/g, "•••••");
    s = s.replace(/\*\*(.+?)\*\*/g, "<b>$1</b>");
    // [[+good news]] and [[-bad news]] from the core.
    return s.replace(/\[\[([+-])(.+?)\]\]/g, (_, k, x) => `<span class="${k === "+" ? "tone-good" : "tone-bad"}">${x}</span>`);
  });
</script>

{#if text}<svelte:element this={tag} class={cls}>{@html html}</svelte:element>{/if}
