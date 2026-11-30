<script lang="ts">
  import { call } from "../lib/core";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { connectSimplefin, refreshPrices } from "../lib/automation";
  import { kind } from "../lib/platform";
  import Icon from "../components/Icon.svelte";

  let step = $state(0);
  let token = $state("");
  let busy = $state(false);
  let prices = $state(true);
  let currency = $state(ui.currency);

  async function connect(e: Event) {
    e.preventDefault();
    busy = true;
    try {
      await connectSimplefin(token);
      toast(t("sf.done"));
      step = 1;
    } catch (err: any) {
      toast(err.message, "error");
    } finally {
      busy = false;
    }
  }
  async function finish() {
    await call("set_setting", { key: "auto_prices", value: prices });
    await call("set_setting", { key: "currency", value: currency });
    ui.currency = currency;
    ui.settings = await call("settings");
    if (prices) refreshPrices().catch(() => {});
    ui.onboarding = false;
    refresh();
  }
</script>

<div class="scrim" role="dialog" aria-modal="true" aria-labelledby="ob-title">
  <div class="card ob">
    {#if step === 0}
      <Icon name="bank" size={32} />
      <h1 id="ob-title">{t("ob.connectTitle")}</h1>
      <p class="muted">{t("ob.connectText")}</p>
      <ol class="steps"><li>{@html t("sf.step1")}</li><li>{t("sf.step2")}</li><li>{t("sf.step3")}</li></ol>
      <form class="stack" onsubmit={connect}>
        <input class="big" type="password" placeholder={t("sf.token")} bind:value={token} aria-label={t("sf.token")} autocomplete="off" />
        <button class="btn primary big" disabled={!token || busy}>{busy ? t("connecting") : t("connect")}</button>
      </form>
      {#if kind === "web"}<p class="warn small">{t("sf.webNote")}</p>{/if}
      <p class="faint small">{t("sf.privacy")}</p>
      <button class="btn plain" onclick={() => (step = 1)}>{t("ob.skipBank")}</button>
    {:else}
      <Icon name="investments" size={32} />
      <h1 id="ob-title">{t("ob.autoTitle")}</h1>
      <label class="line"><span>{t("prices.auto")}<small>{t("prices.help")}</small></span><input class="switch" type="checkbox" bind:checked={prices} /></label>
      <label class="line"><span>{t("currency")}</span><select bind:value={currency}>{#each ["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL"] as c}<option>{c}</option>{/each}</select></label>
      <p class="muted small">{t("ob.more")}</p>
      <button class="btn primary big" onclick={finish}>{t("ob.start")}</button>
    {/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; background: rgba(0,0,0,.3); backdrop-filter: blur(6px); padding: 16px; }
  .ob { width: min(480px, 100%); display: grid; gap: 12px; padding: 26px; max-height: 100%; overflow: auto; }
  .ob > :global(svg) { color: var(--accent); }
  p { margin: 0; }
  .small { font-size: 12px; }
  .steps { margin: 0; padding-left: 18px; color: var(--text-2); display: grid; gap: 4px; }
  .line { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  .line span { display: grid; }
  .line small { color: var(--text-2); font-size: 11.5px; }
</style>
