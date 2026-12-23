<script lang="ts">
  // One suggestion from the account mix.
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui } from "../lib/state.svelte";
  import Icon from "./Icon.svelte";

  let { r }: { r: any } = $props();
  const ICON: Record<string, string> = { heart: "piggy", scale: "compare" };
  const tone = $derived(r.tier <= 1 ? "attn" : "");
  function act() {
    if (r.action === "review") ui.editAccount = "review";
    else if (r.action === "tag_emergency") ui.editAccount = "emergency";
    else if (r.accounts?.[0]) ui.editAccount = r.accounts[0];
    ui.view = "accounts";
  }
</script>

<article class="card rec {tone}">
  <span class="ri"><Icon name={ICON[r.icon] ?? r.icon} /></span>
  <div class="hd">
    {#if r.due}<div class="when">{r.days_left != null && r.days_left <= 60 ? t("adv.daysLeft", { date: day(r.due, "long"), n: r.days_left }) : t("adv.by", { date: day(r.due, "long") })}</div>{/if}
    <h3>{r.title}</h3>
  </div>
  {#if r.gain > 0}<div class="gain"><b class="num">+{money(r.gain, { cents: false })}</b><small>{r.gain_note ? t("adv.gain." + r.gain_note) : t("adv.aYear")}</small></div>{:else}<span></span>{/if}
  <p>{r.body}</p>
  {#if r.meter != null}<div class="bar m"><i style:width="{r.meter}%"></i></div>{/if}
  {#if r.action}<div class="acts"><button class="btn" class:primary={r.action !== "edit"} onclick={act}>{r.action === "review" ? t("at.review") : r.action === "tag_emergency" ? t("adv.pick") : t("adv.open")}</button></div>{/if}
</article>

<style>
  .rec { display: grid; grid-template-columns: 36px minmax(0, 1fr) auto; gap: 4px 12px; align-items: start; padding: 14px 16px; }
  .ri { grid-row: span 3; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 10px; background: var(--accent-soft); color: var(--accent); }
  .rec.attn .ri { background: color-mix(in srgb, var(--warn) 16%, transparent); color: var(--warn); }
  h3 { font-size: 14.5px; line-height: 1.3; margin: 0; }
  .when { font-size: 11.5px; font-weight: 600; color: var(--text-3); }
  p { grid-column: 2 / -1; margin: 0; color: var(--text-2); font-size: 13px; }
  .gain { text-align: right; white-space: nowrap; }
  .gain b { display: block; color: var(--good); font-size: 15px; }
  .gain small { color: var(--text-3); font-size: 11px; }
  .m { grid-column: 2 / -1; height: 6px; margin: 6px 0 2px; }
  .m i { background: var(--accent); }
  .acts { grid-column: 2 / -1; margin-top: 6px; }
  :global(html[data-w="compact"]) .rec { grid-template-columns: 32px minmax(0, 1fr); }
  :global(html[data-w="compact"]) .gain { grid-column: 2; text-align: left; }
  :global(html[data-w="compact"]) .gain b { display: inline; margin-right: 6px; }
</style>
