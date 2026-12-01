<script lang="ts">
  // After a passphrase unlock: offer biometric unlock once, if the device has it.
  import { call } from "../lib/core";
  import { biometricEnroll, biometricName } from "../lib/platform";
  import { t } from "../lib/i18n";
  import { ui, toast } from "../lib/state.svelte";
  import Icon from "./Icon.svelte";

  let busy = $state(false);
  function close() {
    localStorage.setItem("fb.bioAsked", "1");
    ui.bioPrompt = false;
  }
  async function enable() {
    busy = true;
    try {
      const { token } = await call<{ token: string }>("unlock_token");
      localStorage.setItem("fb.bio", await biometricEnroll(token));
      toast(t("bioOn"));
      close();
    } catch (e: any) {
      if (e?.name !== "NotAllowedError") toast(e?.message ?? String(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

<div class="scrim" role="dialog" aria-modal="true" aria-labelledby="bio-title">
  <div class="card box">
    <span class="badge"><Icon name="fingerprint" size={30} /></span>
    <h2 id="bio-title">{t("bio.title", { name: biometricName() })}</h2>
    <p class="muted">{t("bio.text")}</p>
    <button class="btn primary big" onclick={enable} disabled={busy}>{t("bio.turnOn", { name: biometricName() })}</button>
    <button class="btn plain" onclick={close}>{t("bio.notNow")}</button>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 70; display: grid; place-items: center; background: rgba(0,0,0,.3); backdrop-filter: blur(6px); padding: 16px; }
  .box { width: min(380px, 100%); display: grid; gap: 12px; justify-items: center; text-align: center; padding: 26px; }
  .box > * { width: 100%; }
  .badge { width: 60px !important; height: 60px; border-radius: 18px; display: grid; place-items: center; background: var(--accent-soft); color: var(--accent); }
  h2 { font-size: 20px; margin: 0; }
  p { margin: 0; }
</style>
