<script lang="ts">
  import { call, erase } from "../lib/core";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast, setTheme, setHide } from "../lib/state.svelte";
  import { biometricAvailable, biometricEnroll, download, pickFile, isTauri, kind } from "../lib/platform";
  import { openExternal } from "../lib/platform";
  import { connectSimplefin, syncBanks, connectSnaptrade, syncBrokers, snaptradePortal, refreshPrices, registerDevice, syncDevices, runAuto, errText } from "../lib/automation";
  import { check, install, prefs, savePrefs, type UpdateInfo } from "../lib/updates";
  import { PRESETS, testConnection, nextDue, type Target } from "../lib/backup";
  import { RELEASE_KEY_FINGERPRINT, APK_CERT_SHA256, OFFICIAL_WEB_ORIGINS } from "../lib/release";
  import { ago } from "../lib/format";
  import AppIconPicker from "../components/AppIconPicker.svelte";
  import Tile from "../components/Tile.svelte";
  import { AVATARS, type TileColor } from "../lib/tiles";
  import Icon from "../components/Icon.svelte";
  import Strength from "../components/Strength.svelte";
  import Sheet from "../components/Sheet.svelte";
  import qrcode from "qrcode-generator";

  let { onlock }: { onlock: () => void } = $props();

  const SECTIONS = ["general", "appearance", "profile", "features", "security", "connections", "sync", "backup", "data", "updates", "diagnostics"] as const;
  const ICONS: Record<string, string> = { general: "settings", appearance: "brush", profile: "user", features: "toggle", security: "shield", connections: "bank", sync: "cloud", backup: "download", data: "import", updates: "sync", diagnostics: "info" };
  const COLORS: Record<string, TileColor> = { general: "gray", appearance: "pink", profile: "blue", features: "green", security: "red", connections: "teal", sync: "indigo", backup: "orange", data: "purple", updates: "graphite", diagnostics: "gray" };
  const deepLink = (SECTIONS as readonly string[]).includes(ui.settingsSection);
  let section = $state<(typeof SECTIONS)[number]>(deepLink ? (ui.settingsSection as any) : "general");
  ui.settingsSection = "";
  // Phones show the list of sections first, then one section with a back button.
  let picking = $state(!deepLink);
  function open(id: (typeof SECTIONS)[number]) {
    section = id;
    picking = false;
    document.getElementById("main")?.scrollTo(0, 0);
  }
  let s = $derived(ui.settings);
  const avatar = $derived((AVATARS as readonly string[]).includes(s.avatar) ? (s.avatar as string) : "");
  let busy = $state("");

  async function set(key: string, value: unknown) {
    await call("set_setting", { key, value });
    ui.settings = await call("settings");
    if (key === "currency") ui.currency = String(value);
    refresh();
  }
  async function run(label: string, f: () => Promise<unknown>, ok?: string) {
    busy = label;
    try {
      const problems = ((await f()) as { errors?: string[] } | undefined)?.errors;
      if (problems?.length) toast(problems[0], "error");
      else if (ok) toast(ok);
    } catch (e: any) {
      toast(errText(e), "error");
    } finally {
      busy = "";
      ui.settings = await call("settings");
      refresh();
    }
  }

  // ---- profile ----
  let geo = $state<{ states: any[]; metros: any[] }>({ states: [], metros: [] });
  let prof = $state<any>({});
  let profIncome = $state("");
  $effect(() => {
    if (section !== "profile") return;
    Promise.all([call("economy"), call("places")]).then(([e, pl]) => {
      geo = { states: pl.states, metros: pl.cities.map((c: any) => ({ ...c, id: c.id.slice(2) })) };
      prof = { ...e.profile, household: s.profile?.household || "", children: e.profile.children ?? "", age: e.profile.age || "" };
      profIncome = e.profile.income ? String(Math.round(e.profile.income / 100)) : "";
    });
  });
  async function saveProfile(e: Event) {
    e.preventDefault();
    const v = { ...prof, income: Math.round(parseFloat(profIncome.replace(/[^0-9.]/g, "") || "0") * 100), household: Number(prof.household) || 0, children: Number(prof.children) || 0, age: Number(prof.age) || 0 };
    if (!geo.metros.some((m) => m.id === v.metro && m.state === v.state)) v.metro = "";
    await run("profile", () => call("set_setting", { key: "profile", value: v }), t("saved"));
  }
  const FLAGS = ["employed", "self_employed", "student", "homeowner", "first_home_buyer", "has_health_insurance", "veteran", "disability", "pregnant"];

  // ---- features ----
  let features = $state<any[]>([]);
  $effect(() => {
    if (section === "features") { ui.rev; call("features").then((f) => (features = f)); }
  });
  async function setFeature(id: string, on: boolean) {
    await run("feat", () => call("set_feature", { id, on }));
    features = await call("features");
  }
  async function applyStandards() {
    await run("std", async () => {
      const r = await call<{ added: number }>("apply_standards");
      toast(r.added ? t("feat.applied", { n: r.added }) : t("feat.appliedNone"));
    });
  }

  // ---- security ----
  let pw = $state({ old: "", new: "", new2: "" });
  let decoyPass = $state("");
  let decoyOn = $state(false);
  let bioOn = $state(!!localStorage.getItem("fb.bio"));
  let bioAvail = $state(false);
  $effect(() => {
    biometricAvailable().then((b) => (bioAvail = b));
    call("decoy_status").then((d) => (decoyOn = d.enabled));
  });
  async function changePass(e: Event) {
    e.preventDefault();
    if (pw.new !== pw.new2) return toast(t("lock.mismatch"), "error");
    await run("pw", () => call("change_passphrase", { old: pw.old, new: pw.new }), t("passChanged"));
    pw = { old: "", new: "", new2: "" };
    localStorage.removeItem("fb.bio");
    bioOn = false;
  }
  let decoySource = $state<"real" | "generated">("real");
  let decoyVendors = $state<{ vendor: string; name: string; count?: number }[]>([]);
  let decoyExclude = $state<string[]>([]);
  let vendorFilter = $state("");
  $effect(() => {
    if (section !== "security") return;
    call("decoy_vendors").then((r) => {
      decoyVendors = (r.vendors ?? []).map((v: any) => (typeof v === "string" ? { vendor: v, name: v } : { vendor: v.vendor ?? v.id ?? v.key, name: v.name ?? v.vendor ?? v.key, count: v.count }));
      decoyExclude = r.excluded ?? [];
    });
    if (s.decoy_source) decoySource = s.decoy_source;
  });
  async function setDecoy(e: Event) {
    e.preventDefault();
    await run("decoy", () => call("set_decoy", { pass: decoyPass, source: decoySource, exclude: decoyExclude }), t("decoySet"));
    decoyPass = "";
    decoyOn = (await call("decoy_status")).enabled;
  }
  async function toggleBio(on: boolean) {
    if (!on) {
      localStorage.removeItem("fb.bio");
      bioOn = false;
      return;
    }
    await run("bio", async () => {
      const { token } = await call("unlock_token");
      localStorage.setItem("fb.bio", await biometricEnroll(token));
      bioOn = true;
    }, t("bioOn"));
  }
  let confirmErase = $state(false);

  // ---- connections ----
  let sfToken = $state("");
  let stId = $state("");
  let stKey = $state("");

  // ---- sync ----
  let server = $state("");
  let deviceName = $state(navigator.platform || "This device");
  let invite = $state("");
  let linkCode = $state("");
  let joinCode = $state("");
  let devices = $state<any[]>([]);
  async function startSync(e: Event) {
    e.preventDefault();
    await run("sync", async () => {
      await registerDevice(server, deviceName, invite);
      await call("sync_setup", { server });
      await syncDevices();
    }, t("syncOn"));
  }
  async function joinSync(e: Event) {
    e.preventDefault();
    await run("sync", async () => {
      const srv = decodeURIComponent((joinCode.match(/server=([^&]+)/) ?? [])[1] ?? "");
      await registerDevice(srv, deviceName, invite);
      await call("sync_setup", { code: joinCode.trim() });
      await syncDevices();
    }, t("syncOn"));
  }
  async function showCode() {
    const { code } = await call("sync_link_code");
    linkCode = code;
  }
  const qr = $derived.by(() => {
    if (!linkCode) return "";
    const q = qrcode(0, "M");
    q.addData(linkCode);
    q.make();
    return q.createSvgTag({ cellSize: 4, margin: 2, scalable: true });
  });
  async function loadDevices() {
    if (!s.sync_server) return;
    const r = await fetch(s.sync_server.replace(/\/$/, "") + "/v1/devices", { headers: { authorization: `Bearer ${s.sync_token}` } });
    if (r.ok) devices = await r.json();
  }
  async function revoke(id: string) {
    await fetch(s.sync_server.replace(/\/$/, "") + "/v1/devices/" + id, { method: "DELETE", headers: { authorization: `Bearer ${s.sync_token}` } });
    loadDevices();
  }
  $effect(() => {
    if (section === "sync" && s.sync_server) loadDevices();
  });

  // ---- backup ----
  let editingTarget = $state<Target | null>(null);
  let backupPass = $state("");
  const targets = $derived<Target[]>(s.backup_targets ?? []);
  function newTarget(preset: string) {
    const p = PRESETS[preset];
    editingTarget = { id: crypto.randomUUID(), name: t("preset." + preset), preset, url: "", ...p, schedule: { every: "days", n: 1, hour: 3, minute: 0 }, retention: { daily: 7, weekly: 4, monthly: 12 }, wifi_only: true, enabled: true } as Target;
  }
  async function saveTarget(e: Event) {
    e.preventDefault();
    const list = targets.filter((x) => x.id !== editingTarget!.id);
    await set("backup_targets", [...list, $state.snapshot(editingTarget)]);
    editingTarget = null;
  }
  async function deleteTarget(id: string) {
    await set("backup_targets", targets.filter((x) => x.id !== id));
    editingTarget = null;
  }
  async function backupNow() {
    await run("backup", async () => {
      const { data } = await call("backup_create", { passphrase: s.backup_pass || null });
      download(`fluidbudgeting-${new Date().toISOString().slice(0, 10)}.fbbackup`, Uint8Array.from(atob(data), (c) => c.charCodeAt(0)));
    });
  }
  let restoreFile = $state<{ data: string; check: any } | null>(null);
  let restorePass = $state("");
  async function pickRestore() {
    const f = await pickFile(".fbbackup");
    if (!f) return;
    const buf = new Uint8Array(await f.arrayBuffer());
    let bin = "";
    for (const b of buf) bin += String.fromCharCode(b);
    const data = btoa(bin);
    restoreFile = { data, check: await call("backup_verify", { data, passphrase: null }) };
  }
  async function verifyRestore() {
    restoreFile!.check = await call("backup_verify", { data: restoreFile!.data, passphrase: restorePass || null });
  }
  async function doRestore() {
    await run("restore", () => call("backup_restore", { data: restoreFile!.data, passphrase: restorePass || null }), t("restored"));
    restoreFile = null;
  }

  // ---- data ----
  async function exportJson() {
    const d = await call("export_json");
    download(`fluidbudgeting-export-${new Date().toISOString().slice(0, 10)}.json`, JSON.stringify(d, null, 2), "application/json");
  }
  async function exportCsv() {
    const { csv } = await call("export_csv");
    download(`fluidbudgeting-transactions-${new Date().toISOString().slice(0, 10)}.csv`, csv, "text/csv");
  }
  let conflicts = $state<any[]>([]);
  $effect(() => {
    ui.rev;
    call("conflicts").then((c) => (conflicts = c));
  });
  async function resolve(id: string, other: boolean) {
    await call("resolve", { id, take_other: other });
    refresh();
  }

  // ---- updates ----
  let up = $state(prefs());
  let info = $state<UpdateInfo | null>(null);
  let progress = $state(0);
  async function checkNow() {
    await run("check", async () => {
      info = await check();
      up = prefs();
      if (!info.available) toast(t("upToDate"));
    });
  }
  async function updateNow() {
    await run("install", () => install((p) => (progress = p)));
  }
  function savePref<K extends keyof typeof up>(k: K, v: (typeof up)[K]) {
    up[k] = v;
    savePrefs({ [k]: v });
  }
  const officialWeb = OFFICIAL_WEB_ORIGINS.includes(location.origin);
  let selfCheck = $state<{ status: string; detail?: string } | null>(null);
  $effect(() => {
    if (section !== "updates") return;
    if (isTauri) import("@tauri-apps/api/core").then(({ invoke }) => invoke<any>("self_verify").then((r) => (selfCheck = r)).catch(() => (selfCheck = { status: "unknown" })));
    else selfCheck = { status: officialWeb ? "official" : "unknown", detail: location.origin };
  });

  // ---- diagnostics ----
  async function copyDiagnostics() {
    const d = await call("diagnostics");
    const text = JSON.stringify({ ...d, platform: kind, ua: navigator.userAgent, online: navigator.onLine, update: prefs(), lang: navigator.language }, null, 2);
    await navigator.clipboard.writeText(text);
    toast(t("copied"));
  }
</script>

<header class="vh"><h1>{t("nav.settings")}</h1></header>

<div class="layout" class:picking>
  <nav class="sub" aria-label={t("nav.settings")}>
    {#each SECTIONS as id}
      <button aria-current={section === id ? "page" : undefined} onclick={() => open(id)}>{#if id === "profile" && avatar}<img class="avatar" src="./art/avatars/{avatar}.svg" alt="" width="26" height="26" />{:else}<Tile name={ICONS[id]} color={COLORS[id]} />{/if}<span class="lbl">{t("set." + id)}</span><span class="chev"><Icon name="chevron" size={14} /></span></button>
    {/each}
    <div class="phone-actions">
      <button onclick={() => setHide(!ui.hideAmounts)}><span class="ic"><Icon name={ui.hideAmounts ? "eye" : "eyeoff"} size={17} /></span><span class="lbl">{ui.hideAmounts ? t("showAmounts") : t("hideAmounts")}</span></button>
      <button onclick={onlock}><span class="ic"><Icon name="lock" size={17} /></span><span class="lbl">{t("lockNow")}</span></button>
    </div>
  </nav>

  <div class="pane">
    <button class="btn plain back" onclick={() => (picking = true)}><Icon name="back" size={16} />{t("nav.settings")}</button>
    <h2 class="pane-title">{t("set." + section)}</h2>
    {#if section === "general"}
      <section class="card stack">
        <div class="line"><span>{t("currency")}</span><select value={s.currency} onchange={(e) => set("currency", (e.currentTarget as HTMLSelectElement).value)}>{#each ["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL", "SEK", "NOK", "DKK", "PLN", "NZD", "SGD", "HKD", "ZAR"] as c}<option>{c}</option>{/each}</select></div>
        <label class="line"><span>{t("hideAmounts")}<small>{t("hideAmountsHelp")}</small></span><input class="switch" type="checkbox" checked={ui.hideAmounts} onchange={(e) => setHide((e.currentTarget as HTMLInputElement).checked)} /></label>
        <div class="line"><span>{t("ob.replay")}<small>{t("ob.replayHelp")}</small></span><button class="btn" onclick={() => { ui.onboardingReplay = true; ui.onboarding = true; }}>{t("ob.replayBtn")}</button></div>
        <label class="line"><span>{t("budgetAlerts")}</span><input class="switch" type="checkbox" checked={s.budget_alerts !== false} onchange={(e) => set("budget_alerts", (e.currentTarget as HTMLInputElement).checked)} /></label>
        <div class="line"><span>{t("language")}</span><span class="muted">English</span></div>
        <p class="faint small">{t("shortcuts")}</p>
      </section>

    {:else if section === "appearance"}
      <section class="card stack">
        <div class="line"><span>{t("theme")}</span><div class="seg">{#each ["system", "light", "dark"] as th}<button aria-pressed={ui.theme === th} onclick={() => setTheme(th as any)}>{t("theme." + th)}</button>{/each}</div></div>
      </section>
      <section class="card stack">
        <h2>{t("appIcon")}</h2>
        <AppIconPicker />
      </section>

    {:else if section === "profile"}
      <section class="card stack">
        <h2 id="avatar-title">{t("avatar")}</h2>
        <div class="avatars" role="group" aria-labelledby="avatar-title">
          {#each ["", ...AVATARS] as a}
            <button aria-pressed={avatar === a} aria-label={t("avatar." + (a || "none"))} title={t("avatar." + (a || "none"))} onclick={() => set("avatar", a)}>{#if a}<img src="./art/avatars/{a}.svg" alt="" width="52" height="52" />{:else}<Tile name="user" color="blue" size={52} />{/if}</button>
          {/each}
        </div>
      </section>
      <section class="card stack">
        <h2><Icon name="user" /> {t("prof.title")}</h2>
        <p class="muted">{t("prof.help")}</p>
        <form class="stack" onsubmit={saveProfile}>
          <label class="field"><span>{t("prof.job")}</span><input type="text" bind:value={prof.job_title} placeholder={t("prof.jobHint")} autocomplete="organization-title" /></label>
          <div class="grid cols-2">
            <label class="field"><span>{t("prof.state")}</span><select bind:value={prof.state}><option value="">{t("prof.choose")}</option>{#each geo.states as st}<option value={st.code}>{st.name}</option>{/each}</select></label>
            <label class="field"><span>{t("prof.metro")}</span><select bind:value={prof.metro}><option value="">{t("prof.elsewhere")}</option>{#each geo.metros.filter((m) => m.state === prof.state) as m}<option value={m.id}>{m.name}</option>{/each}</select></label>
          </div>
          <div class="grid cols-3">
            <label class="field"><span>{t("prof.household")}</span><input type="number" min="1" max="20" bind:value={prof.household} /></label>
            <label class="field"><span>{t("prof.children")}</span><input type="number" min="0" max="15" bind:value={prof.children} /></label>
            <label class="field"><span>{t("prof.age")}</span><input type="number" min="0" max="120" bind:value={prof.age} /></label>
          </div>
          <div class="grid cols-2">
            <label class="field"><span>{t("prof.income")}</span><input type="text" inputmode="decimal" bind:value={profIncome} placeholder={t("prof.incomeHint")} /></label>
            <label class="field"><span>{t("prof.filing")}</span><select bind:value={prof.filing}><option value="">{t("prof.filingAuto")}</option><option value="single">{t("prof.single")}</option><option value="married">{t("prof.married")}</option></select></label>
          </div>
          <div class="flags">
            {#each FLAGS as f}<label class="row"><input type="checkbox" bind:checked={prof[f]} /> {t("prof." + f)}</label>{/each}
          </div>
          <p class="faint small">{t("prof.privacy")}</p>
          <div><button class="btn primary" disabled={busy === "profile"}>{t("save")}</button></div>
        </form>
      </section>

    {:else if section === "features"}
      <section class="card stack">
        <h2><Icon name="toggle" /> {t("feat.title")}</h2>
        <p class="muted">{t("feat.help")}</p>
        {#each features as f (f.id)}
          <label class="line"><span>{t("feature." + f.id)}<small>{t("featureHelp." + f.id)}</small></span><input class="switch" type="checkbox" checked={f.on} onchange={(e) => setFeature(f.id, (e.currentTarget as HTMLInputElement).checked)} /></label>
        {/each}
      </section>
      <section class="card stack">
        <h2>{t("feat.tuning")}</h2>
        <label class="line"><span>{t("feat.includeRandom")}<small>{t("feat.includeRandomHelp")}</small></span><input class="switch" type="checkbox" checked={s.include_random !== false} onchange={(e) => set("include_random", (e.currentTarget as HTMLInputElement).checked)} /></label>
        <div class="line"><span>{t("feat.emergency")}<small>{t("feat.emergencyHelp")}</small></span>
          <select value={String(s.standards?.emergency_months ?? 0)} onchange={(e) => set("standards", { ...(s.standards ?? {}), emergency_months: Number((e.currentTarget as HTMLSelectElement).value) })}>
            <option value="0">{t("feat.auto")}</option>{#each [1, 2, 3, 4, 6, 9, 12] as n}<option value={String(n)}>{t("dash.months", { n })}</option>{/each}
          </select></div>
        <div class="line"><span>{t("feat.applyStd")}<small>{t("feat.applyStdHelp")}</small></span><button class="btn" disabled={busy === "std"} onclick={applyStandards}>{t("feat.apply")}</button></div>
        {#if (s.dismissed_tips ?? []).length}
          <div class="line"><span>{t("feat.hiddenTips", { n: s.dismissed_tips.length })}</span><button class="btn" onclick={() => set("dismissed_tips", [])}>{t("feat.showTips")}</button></div>
        {/if}
      </section>

    {:else if section === "security"}
      <section class="card stack">
        <h2>{t("sec.lock")}</h2>
        <div class="line"><span>{t("autoLock")}</span><select value={String(s.auto_lock_min ?? 5)} onchange={(e) => set("auto_lock_min", Number((e.currentTarget as HTMLSelectElement).value))}>{#each [1, 2, 5, 15, 30, 0] as m}<option value={String(m)}>{m ? t("minutes", { n: m }) : t("never")}</option>{/each}</select></div>
        <label class="line"><span>{t("privacyScreen")}<small>{t("privacyScreenHelp")}</small></span><input class="switch" type="checkbox" checked={s.privacy_screen !== false} onchange={(e) => set("privacy_screen", (e.currentTarget as HTMLInputElement).checked)} /></label>
        {#if bioAvail}<label class="line"><span>{t("bioUnlock")}<small>{t("bioHelp")}</small></span><input class="switch" type="checkbox" checked={bioOn} onchange={(e) => toggleBio((e.currentTarget as HTMLInputElement).checked)} /></label>{/if}
        <div class="line"><span>{t("wipeAfter")}<small>{t("wipeHelp")}</small></span><select onchange={(e) => call("set_wipe_after", { n: Number((e.currentTarget as HTMLSelectElement).value) })}><option value="0">{t("never")}</option><option value="10">10</option><option value="20">20</option></select></div>
        <button class="btn" onclick={onlock}><Icon name="lock" />{t("lockNow")}</button>
      </section>
      <section class="card stack">
        <h2><Icon name="mask" /> {t("decoy")}</h2>
        <p class="muted">{t("decoyHelp")}</p>
        <form class="row wrap" onsubmit={setDecoy}>
          <input type="password" autocomplete="new-password" placeholder={t("decoyPass")} bind:value={decoyPass} aria-label={t("decoyPass")} />
          <Strength pass={decoyPass} />
          <button class="btn primary" disabled={decoyPass.length < 4 || busy === "decoy"}>{decoyOn ? t("decoyChange") : t("decoyTurnOn")}</button>
          {#if decoyOn}<button type="button" class="btn" onclick={() => run("decoy", () => call("clear_decoy"), t("decoyOff")).then(() => (decoyOn = false))}>{t("decoyTurnOff")}</button>{/if}
        </form>
        <div class="line"><span>{t("decoy.source")}<small>{decoySource === "real" ? t("decoy.realHelp") : t("decoy.genHelp")}</small></span>
          <div class="seg"><button type="button" aria-pressed={decoySource === "real"} onclick={() => (decoySource = "real")}>{t("decoy.real")}</button><button type="button" aria-pressed={decoySource === "generated"} onclick={() => (decoySource = "generated")}>{t("decoy.generated")}</button></div></div>
        {#if decoySource === "real" && decoyVendors.length}
          <details>
            <summary>{t("decoy.exclude", { n: decoyExclude.length })}</summary>
            <p class="faint small">{t("decoy.excludeHelp")}</p>
            <input type="search" placeholder={t("search")} bind:value={vendorFilter} aria-label={t("search")} />
            <div class="vendors">
              {#each decoyVendors.filter((v) => !vendorFilter || v.name.toLowerCase().includes(vendorFilter.toLowerCase())) as v (v.vendor)}
                <label class="row"><input type="checkbox" checked={decoyExclude.includes(v.vendor)} onchange={(e) => { const on = (e.currentTarget as HTMLInputElement).checked; decoyExclude = on ? [...decoyExclude, v.vendor] : decoyExclude.filter((x) => x !== v.vendor); }} /> {v.name}{#if v.count} <span class="faint small">({v.count})</span>{/if}</label>
              {/each}
            </div>
          </details>
        {/if}
        <p class="faint small">{t("decoyNote")}</p>
      </section>
      <section class="card">
        <h2>{t("changePass")}</h2>
        <form class="stack" onsubmit={changePass}>
          <input type="password" autocomplete="current-password" placeholder={t("currentPass")} bind:value={pw.old} aria-label={t("currentPass")} />
          <input type="password" autocomplete="new-password" placeholder={t("newPass")} bind:value={pw.new} aria-label={t("newPass")} />
          <Strength pass={pw.new} />
          <input type="password" autocomplete="new-password" placeholder={t("lock.confirm")} bind:value={pw.new2} aria-label={t("lock.confirm")} />
          <div><button class="btn primary" disabled={!pw.old || pw.new.length < 6}>{t("changePass")}</button></div>
        </form>
      </section>
      <section class="card stack">
        <h2 class="bad">{t("erase")}</h2>
        <p class="muted">{t("eraseHelp")}</p>
        {#if confirmErase}<div class="row"><button class="btn danger" onclick={async () => { await erase(); location.reload(); }}>{t("eraseConfirm")}</button><button class="btn" onclick={() => (confirmErase = false)}>{t("cancel")}</button></div>
        {:else}<div><button class="btn danger" onclick={() => (confirmErase = true)}>{t("erase")}</button></div>{/if}
      </section>

    {:else if section === "connections"}
      <section class="card stack">
        <h2><Icon name="bank" /> {t("sf.title")}</h2>
        <p class="muted">{t("sf.help")}</p>
        {#if s.simplefin_connected}
          <div class="line"><span>{t("sf.connected")}<small>{s.bank_synced_at ? t("lastSync", { when: ago(s.bank_synced_at) }) : ""}</small></span>
            <div class="row"><button class="btn" disabled={!!busy} onclick={() => run("sf", () => syncBanks(), t("synced"))}><Icon name="sync" />{t("syncNow")}</button>
            <button class="btn danger" onclick={() => run("sf", () => call("simplefin_disconnect"))}>{t("disconnect")}</button></div></div>
          {#each s.bank_errors ?? [] as e}<p class="warn small" role="status"><Icon name="warn" /> {e}</p>{/each}
        {:else}
          <ol class="steps"><li>{@html t("sf.step1")}</li><li>{t("sf.step2")}</li><li>{t("sf.step3")}</li></ol>
          <form class="row" onsubmit={(e) => { e.preventDefault(); run("sf", () => connectSimplefin(sfToken), t("sf.done")); }}>
            <input type="password" class="grow" placeholder={t("sf.token")} bind:value={sfToken} aria-label={t("sf.token")} autocomplete="off" />
            <button class="btn primary" disabled={!sfToken || busy === "sf"}>{busy === "sf" ? t("connecting") : t("connect")}</button>
          </form>
          {#if kind === "web" && !s.sync_server}<p class="warn small">{t("sf.webNote")}</p>{/if}
        {/if}
        <p class="faint small">{t("sf.privacy")}</p>
      </section>
      <section class="card stack">
        <h2><Icon name="investments" /> {t("st.title")}</h2>
        <p class="muted">{t("st.help")}</p>
        {#if s.snaptrade_connected}
          <div class="line"><span>{t("st.connected")}<small>{s.brokers_synced_at ? t("lastSync", { when: ago(s.brokers_synced_at) }) : ""}</small></span>
            <div class="row"><button class="btn" disabled={!!busy} onclick={() => run("st", () => syncBrokers(), t("synced"))}><Icon name="sync" />{t("syncNow")}</button>
            <button class="btn" disabled={!!busy} onclick={() => run("st", async () => openExternal(await snaptradePortal()))}><Icon name="plus" />{t("st.addBroker")}</button>
            <button class="btn danger" onclick={() => run("st", () => call("snaptrade_disconnect"))}>{t("disconnect")}</button></div></div>
          {#each s.brokers_broken ?? [] as b (b.id)}
            <div class="line"><span class="warn small"><Icon name="warn" /> {t("st.broken", { name: b.name })}</span>
              <button class="btn" disabled={!!busy} onclick={() => run("st", async () => openExternal(await snaptradePortal(b.id)))}>{t("st.reconnect")}</button></div>
          {/each}
          {#each s.brokers_errors ?? [] as e}<p class="warn small" role="status"><Icon name="warn" /> {e}</p>{/each}
        {:else}
          <ol class="steps"><li>{@html t("st.step1")}</li><li>{t("st.step2")}</li><li>{t("st.step3")}</li></ol>
          <form class="stack" onsubmit={(e) => { e.preventDefault(); run("st", () => connectSnaptrade(stId, stKey), t("st.done")); }}>
            <input type="text" placeholder={t("st.clientId")} bind:value={stId} aria-label={t("st.clientId")} autocomplete="off" spellcheck="false" />
            <div class="row"><input type="password" class="grow" placeholder={t("st.key")} bind:value={stKey} aria-label={t("st.key")} autocomplete="off" />
            <button class="btn primary" disabled={!stId || !stKey || busy === "st"}>{busy === "st" ? t("connecting") : t("connect")}</button></div>
          </form>
          {#if kind === "web" && !s.sync_server}<p class="warn small">{t("sf.webNote")}</p>{/if}
        {/if}
        <p class="faint small">{t("st.privacy")}</p>
      </section>
      <section class="card stack">
        <h2><Icon name="investments" /> {t("prices.title")}</h2>
        <label class="line"><span>{t("prices.auto")}<small>{t("prices.help")}</small></span><input class="switch" type="checkbox" checked={s.auto_prices !== false} onchange={(e) => set("auto_prices", (e.currentTarget as HTMLInputElement).checked)} /></label>
        <div class="row"><button class="btn" onclick={() => run("p", () => refreshPrices(), t("synced"))}><Icon name="sync" />{t("refreshPrices")}</button>{#if s.prices_at}<span class="faint">{t("pricesAgo", { when: ago(s.prices_at) })}</span>{/if}</div>
      </section>

    {:else if section === "sync"}
      <section class="card stack">
        <h2><Icon name="cloud" /> {t("sync.title")}</h2>
        <p class="muted">{t("sync.help")}</p>
        {#if s.sync_server}
          <div class="line"><span>{s.sync_server}<small>{s.devices_synced_at ? t("lastSync", { when: ago(s.devices_synced_at) }) : ""}</small></span><button class="btn" onclick={() => run("s", () => runAuto(true), t("synced"))}><Icon name="sync" />{t("syncNow")}</button></div>
          <div><button class="btn" onclick={showCode}><Icon name="key" />{t("sync.addDevice")}</button></div>
          {#if linkCode}<div class="qr" aria-label={t("sync.qr")}>{@html qr}</div><p class="faint small">{t("sync.codeNote")}</p><input type="text" readonly value={linkCode} aria-label={t("sync.code")} onfocus={(e) => (e.currentTarget as HTMLInputElement).select()} />{/if}
          <h3>{t("sync.devices")}</h3>
          <ul class="list">{#each devices as d}<li><span class="grow"><div class="title">{d.name}</div><div class="sub">{d.last_seen ? t("lastSeen", { when: ago(d.last_seen) }) : ""}</div></span>{#if !d.current}<button class="btn danger" onclick={() => revoke(d.id)}>{t("revoke")}</button>{:else}<span class="chip">{t("thisDevice")}</span>{/if}</li>{/each}</ul>
        {:else}
          <form class="stack" onsubmit={startSync}>
            <h3>{t("sync.new")}</h3>
            <input type="url" placeholder="https://budget.example.com" bind:value={server} required aria-label={t("sync.server")} />
            <div class="row"><input type="text" placeholder={t("sync.deviceName")} bind:value={deviceName} aria-label={t("sync.deviceName")} /><input type="password" placeholder={t("sync.invite")} bind:value={invite} aria-label={t("sync.invite")} /></div>
            <div><button class="btn primary" disabled={busy === "sync"}>{t("sync.start")}</button></div>
          </form>
          <form class="stack" onsubmit={joinSync}>
            <h3>{t("sync.join")}</h3>
            <input type="text" placeholder="fluidbudgeting:sync?…" bind:value={joinCode} required aria-label={t("sync.code")} />
            <div><button class="btn" disabled={busy === "sync"}>{t("sync.joinBtn")}</button></div>
          </form>
        {/if}
      </section>

    {:else if section === "backup"}
      <section class="card stack">
        <h2>{t("backup.title")}</h2>
        <div class="row wrap"><button class="btn primary" onclick={backupNow}><Icon name="download" />{t("backup.now")}</button><button class="btn" onclick={pickRestore}><Icon name="import" />{t("backup.restore")}</button></div>
        <label class="line"><span>{t("backup.encrypt")}<small>{t("backup.encryptHelp")}</small></span><input class="switch" type="checkbox" checked={!s.backup_unencrypted} onchange={(e) => set("backup_unencrypted", !(e.currentTarget as HTMLInputElement).checked)} /></label>
        {#if s.backup_unencrypted}<p class="warn small"><Icon name="warn" /> {t("backup.plainWarn")}</p>{/if}
        {#if !s.backup_unencrypted && !s.backup_pass}<p class="warn small"><Icon name="key" /> {t("backup.needPass")}</p>{/if}
        <form class="row wrap" onsubmit={(e) => { e.preventDefault(); set("backup_pass", backupPass).then(() => { backupPass = ""; toast(t("saved")); }); }}>
          <input type="password" autocomplete="new-password" placeholder={s.backup_pass ? t("backup.passSet") : t("backup.pass")} bind:value={backupPass} aria-label={t("backup.pass")} />
          <button class="btn" disabled={backupPass.length < 8}>{t("save")}</button>
          <Strength pass={backupPass} />
        </form>
        <p class="faint small">{t("backup.encNote")}</p>
      </section>
      <section class="card stack">
        <header><h2>{t("backup.dest")}</h2></header>
        <ul class="list">
          {#each targets as tg (tg.id)}
            <li><span class="grow"><div class="title">{tg.name}</div><div class="sub">{tg.last_ok ? t("backup.last", { when: ago(tg.last_ok) }) : t("backup.never")} · {t("backup.next", { when: new Date(nextDue(tg)).toLocaleString() })}{#if tg.failures}<span class="bad"> · {tg.last_error}</span>{/if}</div></span>
              <button class="btn" onclick={() => (editingTarget = $state.snapshot(tg) as Target)}>{t("edit")}</button></li>
          {/each}
        </ul>
        <div class="row wrap presets">{#each Object.keys(PRESETS) as p}<button class="btn" onclick={() => newTarget(p)}><Icon name="plus" size={12} />{t("preset." + p)}</button>{/each}</div>
        <p class="faint small">{t(kind === "web" ? "backup.webNote" : kind === "android" ? "backup.androidNote" : "backup.desktopNote")}</p>
      </section>

    {:else if section === "data"}
      <section class="card stack">
        <h2>{t("data.export")}</h2>
        <div class="row wrap"><button class="btn" onclick={exportCsv}><Icon name="export" />CSV</button><button class="btn" onclick={exportJson}><Icon name="export" />JSON</button></div>
        <p class="faint small">{t("data.importNote")}</p>
        <div><button class="btn" onclick={() => (ui.view = "transactions")}><Icon name="import" />{t("importFile")}</button></div>
      </section>
      <section class="card stack">
        <h2>{t("conflictsTitle")}</h2>
        {#if conflicts.length}
          <ul class="list">{#each conflicts as c (c.id)}<li><span class="grow"><div class="title">{c.kind} · {c.field ?? t("deletedElsewhere")}</div><div class="sub">{t("kept")}: {JSON.stringify(c.kept)} · {t("other")}: {JSON.stringify(c.other).slice(0, 80)}</div></span>
            <button class="btn" onclick={() => resolve(c.id, false)}>{t("keepCurrent")}</button><button class="btn" onclick={() => resolve(c.id, true)}>{c.field ? t("useOther") : t("restore")}</button></li>{/each}</ul>
        {:else}<p class="muted">{t("noConflicts")}</p>{/if}
      </section>

    {:else if section === "updates"}
      <section class="card stack">
        <h2>{t("about")}</h2>
        <div class="line"><span>FluidBudgeting</span><span class="num">{__APP_VERSION__}</span></div>
        <div class="line"><span>{t("upd.lastCheck")}</span><span class="muted">{up.last_check_ms ? ago(up.last_check_ms) : t("never")}</span></div>
        <div class="row wrap"><button class="btn" onclick={checkNow} disabled={busy === "check"}><Icon name="sync" />{t("upd.check")}</button>
          {#if info?.available || ui.updateReady}<button class="btn primary" onclick={updateNow} disabled={busy === "install"}><Icon name="download" />{busy === "install" && progress ? `${progress}%` : t("upd.now")}</button>{/if}</div>
        {#if info?.available}
          <div class="notes"><strong>{t("upd.version", { v: info.version ?? "" })}</strong>{#if info.verification}<span class="chip {info.verification === 'verified' ? 'good' : info.verification === 'failed' ? 'bad' : ''}">{t("verify." + info.verification)}</span>{/if}
            {#if info.command}<p class="small">{t("upd.via")} <code>{info.command}</code></p>{/if}<pre>{info.notes}</pre></div>
        {/if}
        {#if info?.error}<p class="bad">{info.error}</p>{/if}
        <div class="line"><span>{t("upd.auto")}</span><select value={up.interval} onchange={(e) => savePref("interval", (e.currentTarget as HTMLSelectElement).value as any)}><option value="daily">{t("daily")}</option><option value="weekly">{t("weekly")}</option><option value="manual">{t("manualOnly")}</option></select></div>
        <div class="line"><span>{t("upd.mode")}</span><select value={up.mode} onchange={(e) => savePref("mode", (e.currentTarget as HTMLSelectElement).value as any)}><option value="notify">{t("upd.notify")}</option><option value="download">{t("upd.download")}</option></select></div>
        <div class="line"><span>{t("upd.channel")}<small>{t("upd.betaHelp")}</small></span><div class="seg"><button aria-pressed={up.channel === "stable"} onclick={() => savePref("channel", "stable")}>{t("stable")}</button><button aria-pressed={up.channel === "beta"} onclick={() => savePref("channel", "beta")}>{t("beta")}</button></div></div>
      </section>
      <section class="card stack">
        <h2><Icon name="shield" /> {t("verify.title")}</h2>
        {#if selfCheck}
          <p class={selfCheck.status === "official" ? "good" : selfCheck.status === "mismatch" ? "bad" : "muted"}>
            <Icon name={selfCheck.status === "official" ? "check" : "warn"} /> {t("verify.self." + selfCheck.status)}</p>
          {#if selfCheck.detail}<p class="faint small">{selfCheck.detail}</p>{/if}
        {/if}
        <div class="line"><span>{t("verify.gpg")}</span><code class="fp">{RELEASE_KEY_FINGERPRINT}</code></div>
        {#if kind === "android"}<div class="line"><span>{t("verify.apk")}</span><code class="fp">{APK_CERT_SHA256}</code></div>{/if}
        <p class="faint small">{t("verify.help")}</p>
      </section>

    {:else if section === "diagnostics"}
      <section class="card stack">
        <h2>{t("set.diagnostics")}</h2>
        <p class="muted">{t("diag.help")}</p>
        <div><button class="btn" onclick={copyDiagnostics}>{t("diag.copy")}</button></div>
        <p class="faint small">{t("diag.telemetry")}</p>
      </section>
    {/if}
  </div>
</div>

<Sheet bind:open={() => !!editingTarget, (v) => { if (!v) editingTarget = null; }} title={editingTarget?.name ?? ""}>
  {#if editingTarget}
    {@const tg = editingTarget}
    <form class="stack" onsubmit={saveTarget}>
      <label class="field"><span>{t("name")}</span><input type="text" bind:value={tg.name} required /></label>
      {#if tg.type === "s3"}
        <label class="field"><span>{t("bk.endpoint")}</span><input type="text" bind:value={tg.url} required /></label>
        <div class="grid cols-2"><label class="field"><span>{t("bk.bucket")}</span><input type="text" bind:value={tg.bucket} required /></label><label class="field"><span>{t("bk.region")}</span><input type="text" bind:value={tg.region} /></label></div>
        <div class="grid cols-2"><label class="field"><span>{t("bk.accessKey")}</span><input type="text" bind:value={tg.access_key} autocomplete="off" /></label><label class="field"><span>{t("bk.secret")}</span><input type="password" bind:value={tg.secret} autocomplete="off" /></label></div>
      {:else if tg.type === "server"}
        <label class="field"><span>{t("bk.remote")}</span><input type="text" bind:value={tg.remote} required /></label>
        <p class="faint small">{t("bk.serverNote")}</p>
      {:else}
        <label class="field"><span>URL</span><input type="url" bind:value={tg.url} required /></label>
        <div class="grid cols-2"><label class="field"><span>{t("bk.user")}</span><input type="text" bind:value={tg.username} autocomplete="off" /></label><label class="field"><span>{t("bk.password")}</span><input type="password" bind:value={tg.password} autocomplete="off" /></label></div>
        {#if tg.type === "http"}<label class="field"><span>{t("bk.method")}</span><select bind:value={tg.method}><option>PUT</option><option>POST</option></select></label>{/if}
      {/if}
      <label class="field"><span>{t("bk.folder")}</span><input type="text" bind:value={tg.path} placeholder="fluidbudgeting" /></label>
      <div class="grid cols-2">
        <label class="field"><span>{t("bk.every")}</span><select bind:value={tg.schedule.every}>{#each ["minutes", "hours", "days", "weeks", "months", "cron"] as e}<option value={e}>{t("bk.e." + e)}</option>{/each}</select></label>
        {#if tg.schedule.every === "cron"}<label class="field"><span>Cron</span><input type="text" bind:value={tg.schedule.expr} placeholder="0 3 * * *" /></label>
        {:else}<label class="field"><span>N</span><input type="number" min="1" bind:value={tg.schedule.n} /></label>{/if}
      </div>
      {#if ["days", "weeks", "months"].includes(tg.schedule.every)}<div class="grid cols-2"><label class="field"><span>{t("bk.hour")}</span><input type="number" min="0" max="23" bind:value={tg.schedule.hour} /></label><label class="field"><span>{t("bk.minute")}</span><input type="number" min="0" max="59" bind:value={tg.schedule.minute} /></label></div>{/if}
      <div class="grid cols-2"><label class="field"><span>{t("bk.keepLast")}</span><input type="number" min="0" bind:value={tg.retention.keep_last} /></label><label class="field"><span>{t("bk.daily")}</span><input type="number" min="0" bind:value={tg.retention.daily} /></label></div>
      <div class="grid cols-2"><label class="field"><span>{t("bk.weekly")}</span><input type="number" min="0" bind:value={tg.retention.weekly} /></label><label class="field"><span>{t("bk.monthly")}</span><input type="number" min="0" bind:value={tg.retention.monthly} /></label></div>
      {#if kind === "android"}<label class="row"><input class="switch" type="checkbox" bind:checked={tg.wifi_only} /> {t("bk.wifi")}</label><label class="row"><input class="switch" type="checkbox" bind:checked={tg.charging_only} /> {t("bk.charging")}</label>{/if}
      <label class="row"><input class="switch" type="checkbox" bind:checked={tg.enabled} /> {t("enabled")}</label>
      <footer><button type="button" class="btn danger" onclick={() => deleteTarget(tg.id)}>{t("delete")}</button><span class="spacer"></span>
        <button type="button" class="btn" onclick={() => run("test", () => testConnection($state.snapshot(tg) as Target), t("bk.testOk"))}>{t("bk.test")}</button><button class="btn primary">{t("save")}</button></footer>
    </form>
  {/if}
</Sheet>

<Sheet bind:open={() => !!restoreFile, (v) => { if (!v) restoreFile = null; }} title={t("backup.restore")}>
  {#if restoreFile}
    {@const c = restoreFile.check}
    {#if c.encrypted && !c.ok}<div class="row"><input type="password" placeholder={t("backup.pass")} bind:value={restorePass} aria-label={t("backup.pass")} /><button class="btn" onclick={verifyRestore}>{t("check")}</button></div>{/if}
    {#if c.ok}
      <p class="good"><Icon name="check" /> {t("backup.valid")}</p>
      <p class="muted">{t("backup.dry", { accounts: c.accounts, txns: c.transactions, date: c.created, v: c.app_version })}</p>
      <p class="warn small">{t("backup.replaceWarn")}</p>
      <footer><button class="btn" onclick={() => (restoreFile = null)}>{t("cancel")}</button><button class="btn primary" onclick={doRestore}>{t("backup.restoreNow")}</button></footer>
    {:else if c.error}<p class="bad">{c.error}</p>{/if}
  {/if}
</Sheet>

<style>
  .flags { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 6px 12px; }
  .vendors { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 4px 12px; max-height: 260px; overflow: auto; margin-top: 8px; }
  details summary { cursor: pointer; font-weight: 550; }
  .layout { display: grid; grid-template-columns: 216px 1fr; gap: 18px; align-items: start; }
  .sub { display: grid; gap: 2px; position: sticky; top: 0; }
  .sub button { display: flex; align-items: center; gap: 10px; text-align: left; border: 0; background: none; padding: 5px 8px; border-radius: 7px; font-weight: 500; color: var(--text); }
  .sub button:hover { background: var(--line); }
  .sub button[aria-current="page"] { background: var(--accent-soft); font-weight: 600; }
  .pane { display: grid; gap: 14px; max-width: 760px; min-width: 0; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 34px; padding: 2px 0; border-bottom: 0.5px solid var(--line); }
  .line:last-of-type { border-bottom: 0; }
  .line > span:first-child { display: grid; }
  .line small { font-size: 11.5px; color: var(--text-2); font-weight: 400; }
  h2 { display: flex; align-items: center; gap: 8px; }
  .small { font-size: 11.5px; }
  p { margin: 0; }
  .steps { margin: 0; padding-left: 18px; color: var(--text-2); display: grid; gap: 4px; }
  .grow { flex: 1; }
  .qr { width: 200px; background: #fff; padding: 6px; border-radius: 10px; }
  .notes pre { white-space: pre-wrap; font: 12px/1.5 var(--font); color: var(--text-2); max-height: 220px; overflow: auto; }
  .fp { font: 11.5px var(--mono); word-break: break-all; text-align: right; }
  .presets .btn { height: 26px; font-size: 12px; }
  .chev, .phone-actions, .back, .pane-title { display: none; }
  .avatar { border-radius: 50%; flex: none; }
  .avatars { display: flex; flex-wrap: wrap; gap: 8px; }
  .avatars button { display: grid; border: 0; background: none; padding: 5px; border-radius: 18px; }
  .avatars button:hover { background: var(--line); }
  .avatars button[aria-pressed="true"] { background: var(--accent-soft); box-shadow: inset 0 0 0 2px var(--accent); }
  @media (max-width: 760px) {
    .layout { grid-template-columns: minmax(0, 1fr); }
    .layout.picking .pane, .layout:not(.picking) .sub { display: none; }
    .sub { position: static; background: var(--card); border-radius: var(--radius); border: 0.5px solid var(--line); box-shadow: var(--shadow); padding: 4px 0; gap: 0; }
    .sub button { display: flex; align-items: center; gap: 12px; padding: 0 14px; min-height: 50px; border-radius: 0; font-size: 15px; border-bottom: 0.5px solid var(--line); }
    .sub button[aria-current="page"] { background: none; color: var(--text); }
    .sub .ic { display: grid; place-items: center; width: 26px; height: 26px; border-radius: 6px; background: var(--accent-soft); color: var(--accent); flex: none; }
    .sub .lbl { flex: 1; min-width: 0; }
    .sub .chev { display: block; color: var(--text-3); }
    .phone-actions { display: grid; margin-top: 10px; border-top: 6px solid var(--bg); }
    .phone-actions button:last-child { border-bottom: 0; }
    .back { display: inline-flex; justify-self: start; padding-left: 0; gap: 4px; }
    .pane-title { display: block; font-size: 22px; margin: -4px 0 2px; }
    .line { flex-wrap: wrap; }
    .line > span:first-child { min-width: 0; flex: 1 1 160px; }
    .line select { max-width: 100%; }
    .pane :global(form.row), .pane :global(.row:has(> input)) { flex-wrap: wrap; }
    .pane :global(.row > input) { min-width: 0; flex: 1 1 160px; }
  }
</style>
