<script lang="ts">
  import { call } from "../lib/core";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";

  let links = $state<any[]>([]);
  let used = $state<Set<string>>(new Set());
  let open = $state(false);
  let draft = $state({ name: "", web: "", kind: "bank" });
  let filter = $state("");

  $effect(() => {
    ui.rev;
    call("list", { kind: "link" }).then((l) => (links = l.sort((a: any, b: any) => a.name.localeCompare(b.name))));
    call("list", { kind: "account" }).then((a) => (used = new Set(a.map((x: any) => x.link).filter(Boolean))));
  });
  const shown = $derived(links.filter((l) => !filter || l.name.toLowerCase().includes(filter.toLowerCase())).sort((a, b) => Number(used.has(b.id)) - Number(used.has(a.id))));

  async function go(l: any) {
    try {
      await openExternal(l.web);
    } catch (e: any) {
      toast(e.message, "error");
    }
  }
  async function add(e: Event) {
    e.preventDefault();
    if (!/^https:\/\//.test(draft.web)) return toast(t("httpsOnly"), "error");
    await call("put", { kind: "link", value: { ...draft } });
    open = false;
    draft = { name: "", web: "", kind: "bank" };
    refresh();
  }
  const initials = (n: string) => n.split(/\s+/).map((w) => w[0]).join("").slice(0, 2).toUpperCase();
</script>

<header class="vh">
  <h1>{t("nav.apps")}</h1>
  <input type="search" placeholder={t("search")} bind:value={filter} aria-label={t("search")} />
  <button class="btn primary" onclick={() => (open = true)}><Icon name="plus" />{t("addLink")}</button>
</header>
<p class="muted intro">{t("appsIntro")}</p>

<div class="tiles">
  {#each shown as l (l.id)}
    <button class="tile" onclick={() => go(l)}>
      <span class="logo" aria-hidden="true">{initials(l.name)}</span>
      <span class="nm">{l.name}</span>
      <span class="faint kind">{t("linkKind." + (l.kind || "bank"))}{#if used.has(l.id)} · {t("yours")}{/if}</span>
    </button>
  {/each}
</div>

<Sheet bind:open title={t("addLink")}>
  <form onsubmit={add} class="stack">
    <label class="field"><span>{t("name")}</span><input type="text" bind:value={draft.name} required /></label>
    <label class="field"><span>{t("website")}</span><input type="url" bind:value={draft.web} placeholder="https://" required /></label>
    <label class="field"><span>{t("type")}</span><select bind:value={draft.kind}>{#each ["bank", "card", "broker", "crypto", "payments"] as k}<option value={k}>{t("linkKind." + k)}</option>{/each}</select></label>
    <footer><button type="button" class="btn" onclick={() => (open = false)}>{t("cancel")}</button><button class="btn primary">{t("add")}</button></footer>
  </form>
</Sheet>

<style>
  .intro { margin: -8px 0 16px; max-width: 70ch; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; }
  .tile { display: grid; justify-items: center; gap: 6px; padding: 18px 10px 14px; border-radius: var(--radius); border: 0.5px solid var(--line); background: var(--card); box-shadow: var(--shadow); text-align: center; }
  .tile:hover { background: var(--card-2); }
  .logo { width: 46px; height: 46px; border-radius: 12px; display: grid; place-items: center; font-weight: 700; color: #fff; background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 55%, #000)); }
  .nm { font-weight: 600; }
  .kind { font-size: 11.5px; }
</style>
