<script lang="ts">
  // Settings > Appearance > App icon (approved in mockups/app-icons).
  import { ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n";
  import { APP_ICONS, chooseIcon, noteKey, type AppIcon } from "../lib/appicon";
  let error = $state("");
  let busy = $state(false);
  let group = $state<HTMLElement>();
  async function pick(v: AppIcon) {
    if (busy || v === ui.appIcon) return;
    busy = true;
    error = "";
    try {
      await chooseIcon(v);
      ui.appIcon = v;
    } catch {
      error = t("appIcon.failed");
    }
    busy = false;
  }
  function keys(e: KeyboardEvent) {
    const d = ({ ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 } as Record<string, number>)[e.key];
    if (!d || !group) return;
    e.preventDefault();
    const all = [...group.querySelectorAll<HTMLElement>("[role=radio]")];
    const i = (all.indexOf(e.target as HTMLElement) + d + all.length) % all.length;
    all[i].focus();
    pick(APP_ICONS[i]);
  }
</script>

<div class="icons" role="radiogroup" tabindex="-1" aria-label={t("appIcon")} aria-describedby="app-icon-note" bind:this={group} onkeydown={keys}>
  {#each APP_ICONS as v}
    <button role="radio" aria-checked={ui.appIcon === v} tabindex={ui.appIcon === v ? 0 : -1} data-icon={v} onclick={() => pick(v)}>
      <img src="./icons/app/{v}.png" alt="" width="64" height="64" /><span>{t("appIcon." + v)}</span>
    </button>
  {/each}
</div>
<p class="note" id="app-icon-note">{t(noteKey)}</p>
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  .icons { display: grid; grid-template-columns: repeat(auto-fill, minmax(84px, 1fr)); gap: 6px; }
  button { display: grid; justify-items: center; gap: 2px; border: 0; background: none; color: var(--text); padding: 6px 4px 8px; border-radius: 14px; font-size: 12.5px; }
  button:hover { background: var(--line); }
  button[aria-checked="true"] { background: var(--accent-soft); box-shadow: inset 0 0 0 2px var(--accent); font-weight: 600; }
  p { margin: 0; font-size: 12.5px; color: var(--text-2); }
  .error { color: var(--bad); }
</style>
