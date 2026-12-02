<script lang="ts">
  // How hard a new passphrase is to guess, worked out by the core as you type.
  import { call } from "../lib/core";
  import { t } from "../lib/i18n";

  let { pass = "" }: { pass?: string } = $props();
  let r = $state<{ score: number; warning: string; suggestion: string } | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const p = pass;
    clearTimeout(timer);
    if (!p) return void (r = null);
    timer = setTimeout(() => call("pass_strength", { pass: p }).then((x) => (r = x)).catch(() => {}), 120);
  });
  const COLORS = ["var(--bad)", "var(--bad)", "var(--warn)", "var(--good)", "var(--good)"];
</script>

{#if r}
  <div class="strength" aria-live="polite">
    <div class="bars" aria-hidden="true">{#each [0, 1, 2, 3] as i}<i style:background={i < Math.max(1, r.score) ? COLORS[r.score] : undefined}></i>{/each}</div>
    <span class="lbl" style:color={COLORS[r.score]}>{t("strength." + r.score)}</span>
    {#if r.warning}<span class="why">{r.warning} {r.suggestion}</span>{/if}
  </div>
{/if}

<style>
  .strength { flex-basis: 100%; width: 100%; display: grid; grid-template-columns: auto 1fr; gap: 2px 10px; align-items: center; font-size: 12.5px; text-align: left; }
  .bars { display: flex; gap: 3px; }
  .bars i { width: 22px; height: 4px; border-radius: 2px; background: var(--track); }
  .lbl { font-weight: 600; }
  .why { grid-column: 1 / -1; color: var(--text-2); line-height: 1.4; }
</style>
