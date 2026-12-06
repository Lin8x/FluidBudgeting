<script lang="ts">
  // Suggestions from your account mix: emergency fund, idle cash, card debt, contribution room, tax mix.
  import { call } from "../lib/core";
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui } from "../lib/state.svelte";
  import MixRec from "../components/MixRec.svelte";
  import Icon from "../components/Icon.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";

  let mix = $state<any>(null);
  let count = $state(0);
  $effect(() => {
    ui.rev;
    call("account_mix").then((m) => (mix = m));
    call("list", { kind: "account" }).then((a) => (count = a.length));
  });
  const TIERS = [[0], [1], [2], [3], [4]];
</script>

<header class="vh"><h1>{t("nav.advice")}</h1></header>

{#if mix && !count}
  <div class="empty card"><EmptyArt kind="coins" /><p>{t("adv.empty")}</p><button class="btn primary" onclick={() => (ui.view = "accounts")}>{t("addAccount")}</button></div>
{:else if mix}
  <section class="card advh">
    <div><span class="label">{t("adv.fromMix")}</span><div class="big num">+{money(mix.yearly, { cents: false })} <span class="muted per">{t("adv.aYear")}</span></div></div>
    <p class="muted">{t("adv.heroBody")}</p>
  </section>
  {#each TIERS as tier, i}
    {@const list = mix.recs.filter((r: any) => tier.includes(r.tier))}
    {#if list.length}
      <h2 class="sec">{t("adv.tier" + i)}</h2>
      <div class="recs">{#each list as r (r.id)}<MixRec {r} />{/each}</div>
    {/if}
  {/each}
  {#if !mix.recs.length}<p class="faint">{t("adv.allGood")}</p>{/if}
  {#if mix.good.length}
    <h2 class="sec">{t("adv.good")}</h2>
    <div class="recs">
      {#each mix.good as g (g.id + g.title)}
        <article class="card good"><span class="ri"><Icon name="check" /></span><div><h3>{g.title}</h3><p class="muted">{g.body}</p></div></article>
      {/each}
    </div>
  {/if}
{/if}

<style>
  .advh { display: flex; flex-wrap: wrap; gap: 8px 26px; align-items: center; margin-bottom: 6px; }
  .advh p { max-width: 56ch; margin: 0; }
  .label { font-size: 12px; color: var(--text-2); }
  .big { font-size: clamp(26px, 4vw, 32px); font-weight: 680; letter-spacing: -0.015em; }
  .per { font-size: 14px; font-weight: 500; }
  .sec { font-size: 13px; font-weight: 650; color: var(--text-2); margin: 18px 0 8px; }
  .recs { display: grid; gap: 10px; }
  .good { display: grid; grid-template-columns: 36px 1fr; gap: 12px; padding: 14px 16px; }
  .good .ri { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 10px; background: color-mix(in srgb, var(--good) 14%, transparent); color: var(--good); }
  .good h3 { font-size: 14.5px; margin: 0 0 2px; }
  .good p { margin: 0; font-size: 13px; }
</style>
