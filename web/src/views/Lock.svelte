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
  let shake = $state(0);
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

  function fail(msg: string) {
    error = msg;
    shake++;
  }

  async function submit(e: Event) {
    e.preventDefault();
    error = "";
    if (creating) {
      if (pass.length < 6) return fail(t("lock.tooShort"));
      if (pass !== pass2) return fail(t("lock.mismatch"));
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
        fail(t("lock.wiped"));
      } else fail(m === "Wrong passphrase" ? t("lock.wrong") : m);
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
  {#key shake}
  <form class="panel" class:shake={shake > 0} onsubmit={submit}>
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
    {#if creating}
      <div class="kinds" role="radiogroup" aria-label={t("lock.startWith")}>
        <label class="kind" class:on={!sample}><input type="radio" name="kind" checked={!sample} onchange={() => (sample = false)} /><span><b>{t("lock.own")}</b><small>{t("lock.ownText")}</small></span></label>
        <label class="kind" class:on={sample}><input type="radio" name="kind" checked={sample} onchange={() => (sample = true)} /><span><b>{t("lock.sample")}</b><small>{t("lock.sampleText")}</small></span></label>
      </div>
    {/if}
    <button class="btn primary big" disabled={busy || wait > 0 || !pass}>
      {#if busy}<span class="spinning"><Icon name="sync" /></span>{creating ? t("lock.creating") : t("lock.unlocking")}{:else}<Icon name={creating ? "lock" : "unlock"} />{creating ? t("lock.create") : t("lock.unlock")}{/if}
    </button>
    {#if !creating && bio}
      <button type="button" class="btn big" onclick={tryBio}><Icon name="fingerprint" />{t("lock.bioWith", { name: biometricName() })}</button>
    {/if}
    <p class="faint small foot"><Icon name="shield" size={13} /> {t("lock.privacy")}</p>
  </form>
  {/key}
</main>

<style>
  .lock { height: 100%; display: grid; place-items: center; padding: 24px; background: radial-gradient(1200px 600px at 20% 0%, color-mix(in srgb, var(--accent) 16%, transparent), transparent), radial-gradient(900px 500px at 100% 100%, color-mix(in srgb, var(--series-3) 14%, transparent), transparent), var(--bg); }
  .panel { width: min(360px, 100%); display: grid; gap: 12px; text-align: center; justify-items: center; }
  .panel > * { width: 100%; }
  .panel img { width: 72px; border-radius: 18px; box-shadow: var(--shadow); animation: pop 600ms var(--ease-spring) both; }
  .panel > :global(*) { animation: rise var(--t-slow) var(--ease-out) both; }
  .panel > :global(:nth-child(n + 3)) { animation-delay: 80ms; }
  .panel.shake { animation: shake 360ms var(--ease-out); }
  .panel.shake > :global(*) { animation: none; }
  .kinds { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; text-align: left; }
  .kind { display: grid; grid-template-columns: 16px 1fr; gap: 8px; align-items: start; padding: 10px 12px; border-radius: 12px; border: 0.5px solid var(--line-strong); background: var(--card); cursor: pointer; transition: border-color var(--t-fast), box-shadow var(--t-base), background var(--t-base); }
  .kind.on { border-color: var(--accent); box-shadow: 0 0 0 1.5px var(--accent) inset; background: var(--accent-soft); }
  .kind input { margin: 2px 0 0; accent-color: var(--accent); }
  .kind span { display: grid; gap: 1px; font-size: 13px; }
  .kind small { color: var(--text-2); font-size: 12px; line-height: 1.35; }
  h1 { font-size: 24px; }
  p { margin: 0; }
  .small { font-size: 12px; }
  .foot { display: flex; gap: 6px; justify-content: center; align-items: center; margin-top: 8px; }
</style>
