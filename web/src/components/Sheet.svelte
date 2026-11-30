<script lang="ts">
  import type { Snippet } from "svelte";
  let { open = $bindable(false), title, children }: { open: boolean; title: string; children: Snippet } = $props();
  let d: HTMLDialogElement;
  $effect(() => {
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  });
</script>

<dialog class="sheet" bind:this={d} onclose={() => (open = false)} aria-label={title}>
  {#if open}
    <div class="body">
      <h2>{title}</h2>
      {@render children()}
    </div>
  {/if}
</dialog>
