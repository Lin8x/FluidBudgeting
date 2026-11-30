<script lang="ts">
  // A chart that opens full size. The snippet gets `big` so it can draw larger, add a table, etc.
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  let { title, children }: { title: string; children: Snippet<[boolean]> } = $props();
  let open = $state(false);
  let d: HTMLDialogElement;
  $effect(() => {
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  });
</script>

<div class="ex">
  <button class="icon-btn open" title={t("chart.expand")} aria-label="{t('chart.expand')}: {title}" onclick={() => (open = true)}><Icon name="expand" /></button>
  {@render children(false)}
</div>

<dialog class="big" bind:this={d} onclose={() => (open = false)} aria-label={title}>
  {#if open}
    <header><h2>{title}</h2><button class="icon-btn" aria-label={t("close")} onclick={() => (open = false)}><Icon name="close" /></button></header>
    <div class="body">{@render children(true)}</div>
  {/if}
</dialog>

<style>
  .ex { position: relative; }
  .open { position: absolute; top: -6px; right: -6px; z-index: 2; opacity: .7; }
  .ex:hover .open, .open:focus-visible { opacity: 1; }
  dialog.big { border: 0.5px solid var(--line-strong); border-radius: 16px; padding: 0; background: var(--window); color: var(--text); box-shadow: 0 24px 80px rgba(0,0,0,.35); width: min(1100px, calc(100vw - 32px)); max-height: calc(100vh - 40px); }
  dialog.big::backdrop { background: rgba(0,0,0,.35); backdrop-filter: blur(3px); }
  header { display: flex; align-items: center; justify-content: space-between; padding: 18px 22px 0; }
  .body { padding: 16px 22px 22px; overflow: auto; max-height: calc(100vh - 120px); }
</style>
