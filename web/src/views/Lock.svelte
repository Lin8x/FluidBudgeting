<script lang="ts">
  import * as core from "../lib/core";
  import { biometricAvailable, biometricUnlock, biometricName } from "../lib/platform";
  import { t } from "../lib/i18n";
  import { ui, toast } from "../lib/state.svelte";
  import Icon from "../components/Icon.svelte";
  import Strength from "../components/Strength.svelte";

  let { onunlock }: { onunlock: () => void } = $props();

  let pass = $state("");
  let pass2 = $state("");
  let error = $state("");
  let busy = $state(false);
  let sample = $state(false);
  let wait = $state(0);
  let bio = $state(!!localStorage.getItem("fb.bio"));
  let input: HTMLInputElement | undefined = $state();
  const creating = $derived(!ui.hasVault);

  $effect(() => {
    input?.focus();
    const s = core.status();
    wait = s.wait_ms;
    const id = setInterval(() => (wait = core.status().wait_ms), 1000);
    return () => clearInterval(id);
  });

  async function submit(e: Event) {
    e.preventDefault();
    error = "";
    if (creating) {
      if (pass.length < 6) return (error = t("lock.tooShort"));
      if (pass !== pass2) return (error = t("lock.mismatch"));
    }
    busy = true;
    try {
      if (creating) {
        await core.create(pass, sample);
        ui.hasVault = true;
        ui.onboarding = true;
      } else {
        await core.unlock(pass);
      }
      pass = pass2 = "";
      onunlock();
    } catch (err: any) {
      const m = String(err?.message ?? err);
      if (m === "wiped") {
        ui.hasVault = false;
        error = t("lock.wiped");
      } else error = m === "Wrong passphrase" ? t("lock.wrong") : m;
      wait = core.status().wait_ms;
    } finally {
      busy = false;
    }
  }

  async function tryBio() {
    try {
      const token = await biometricUnlock(localStorage.getItem("fb.bio")!);
      await core.unlockWithToken(token);
      onunlock();
    } catch (e: any) {
      if (e?.name !== "NotAllowedError") toast(e.message ?? String(e), "error");
    }
  }

  $effect(() => {
    if (bio && ui.hasVault) biometricAvailable().then((ok) => { if (ok) tryBio(); });
  });
</script>

<main class="lock">
  <form class="panel" onsubmit={submit}>
    <img src="./icons/icon-192.png" alt="" width="72" height="72" />
    <h1>FluidBudgeting</h1>
    <p class="muted">{creating ? t("lock.createIntro") : t("lock.locked")}</p>
    <label class="sr-only" for="pass">{t("lock.passphrase")}</label>
    <input id="pass" class="big" type="password" autocomplete={creating ? "new-password" : "current-password"} placeholder={t("lock.passphrase")} bind:value={pass} bind:this={input} disabled={wait > 0} />
    {#if creating}
      <label class="sr-only" for="pass2">{t("lock.confirm")}</label>
      <input id="pass2" class="big" type="password" autocomplete="new-password" placeholder={t("lock.confirm")} bind:value={pass2} />
      <Strength {pass} />
      <p class="faint small">{t("lock.createHint")}</p>
    {/if}
    {#if error}<p class="bad" role="alert">{error}</p>{/if}
    {#if wait > 0}<p class="warn" role="status">{t("lock.wait", { s: Math.ceil(wait / 1000) })}</p>{/if}
    <button class="btn primary big" disabled={busy || wait > 0 || !pass}>
      <Icon name={creating ? "lock" : "unlock"} />{creating ? t("lock.create") : t("lock.unlock")}
    </button>
    {#if !creating && bio}
      <button type="button" class="btn big" onclick={tryBio}><Icon name="fingerprint" />{t("lock.bioWith", { name: biometricName() })}</button>
    {/if}
    {#if creating}
      <label class="row sample"><input type="checkbox" bind:checked={sample} /> {t("lock.demo")}</label>
    {/if}
    <p class="faint small foot"><Icon name="shield" size={13} /> {t("lock.privacy")}</p>
  </form>
</main>

<style>
  .lock { height: 100%; display: grid; place-items: center; padding: 24px; background: radial-gradient(1200px 600px at 20% 0%, color-mix(in srgb, var(--accent) 16%, transparent), transparent), radial-gradient(900px 500px at 100% 100%, color-mix(in srgb, var(--series-3) 14%, transparent), transparent), var(--bg); }
  .panel { width: min(360px, 100%); display: grid; gap: 12px; text-align: center; justify-items: center; }
  .panel > * { width: 100%; }
  .panel img { width: 72px; border-radius: 18px; box-shadow: var(--shadow); }
  h1 { font-size: 24px; }
  p { margin: 0; }
  .small { font-size: 12px; }
  .sample { justify-content: center; color: var(--text-2); }
  .foot { display: flex; gap: 6px; justify-content: center; align-items: center; margin-top: 8px; }
</style>
