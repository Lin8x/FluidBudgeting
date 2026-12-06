<script lang="ts">
  import { call } from "../lib/core";
  import { money, day, today } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";
  import Delta from "../components/Delta.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";
  import { milestone, confettiAt } from "../lib/motion";

  const KINDS = ["save", "spend_less", "pay_off", "net_worth", "invest"];
  const PERIODS = ["month", "last_month", "month_yoy", "ytd"];
  const statusTone: Record<string, string> = { done: "good", on_track: "good", behind: "bad", over: "bad" };

  let goals = $state<any[]>([]);
  let period = $state("month");
  let cmp = $state<any>(null);
  let cats = $state<any[]>([]);
  let accounts = $state<any[]>([]);
  let open = $state(false);
  let draft = $state<any>({});
  let showArchived = $state(false);

  $effect(() => {
    ui.rev;
    call("goals").then((g) => {
      goals = g;
      // Celebrate a goal that crossed 50%, 75% or 100% since you last looked.
      for (const x of g) {
        if (x.archived || x.kind === "spend_less") continue;
        const m = milestone(x.id, x.progress);
        if (m) {
          setTimeout(() => confettiAt(document.querySelector(`[data-goal="${x.id}"]`)), 500);
          toast(m === 100 ? t("goals.reached", { name: x.name }) : t("goals.milestone", { pct: m, name: x.name }));
          break;
        }
      }
    });
    call("list", { kind: "category" }).then((c) => (cats = c.sort((a: any, b: any) => a.name.localeCompare(b.name))));
    call("list", { kind: "account" }).then((a) => (accounts = a));
  });
  $effect(() => {
    ui.rev;
    call("compare", { period }).then((r) => (cmp = r));
  });

  const debtAccounts = $derived(accounts.filter((a) => ["credit", "loan", "mortgage"].includes(a.kind)));
  const saveAccounts = $derived(accounts.filter((a) => !["credit", "loan", "mortgage", "property", "vehicle"].includes(a.kind)));
  const shown = $derived(goals.filter((g) => showArchived || !g.archived));

  function edit(g?: any) {
    draft = g
      ? { ...g, target: g.target ? (g.target / 100).toFixed(0) : "", useCut: g.cut_pct > 0 }
      : { name: "", kind: "save", target: "", category: "", account: "", cut_pct: 10, due: "", useCut: false };
    open = true;
  }
  async function save(e: Event) {
    e.preventDefault();
    const v: any = { ...draft, target: Math.round(parseFloat(String(draft.target || "0")) * 100), cut_pct: draft.kind === "spend_less" && draft.useCut ? Number(draft.cut_pct) || 0 : 0 };
    delete v.useCut;
    for (const k of ["current", "progress", "status", "per_month", "detail"]) delete v[k];
    if (!v.id) {
      v.created = today();
      if (v.kind === "pay_off") {
        const d = await call<any>("debts");
        v.start = v.account ? (d.debts.find((x: any) => x.id === v.account)?.balance ?? 0) : d.total;
      }
    }
    if (!v.name) v.name = t("goals.kind." + v.kind);
    await call("put", { kind: "goal", value: v });
    open = false;
    toast(t("saved"));
    refresh();
  }
  async function remove() {
    await call("delete", { kind: "goal", id: draft.id });
    open = false;
    refresh();
  }
  async function archive(g: any, on: boolean) {
    await call("put", { kind: "goal", value: { id: g.id, archived: on } });
    refresh();
  }
</script>

<header class="vh">
  <h1>{t("nav.goals")}</h1>
  <span class="spacer"></span>
  <label class="row small"><input type="checkbox" bind:checked={showArchived} /> {t("goals.showArchived")}</label>
  <button class="btn primary" onclick={() => edit()}><Icon name="plus" />{t("goals.add")}</button>
</header>

{#if ui.settings.features?.goals !== false}
<div class="grid cols-2">
  {#each shown as g (g.id)}
    <section class="card goal" class:archived={g.archived}>
      <header><h3>{g.name}</h3><span class="chip {statusTone[g.status] ?? ''}">{t("goals.status." + g.status)}</span></header>
      <div class="row"><span class="hero num">{money(g.current, { cents: false })}</span><span class="faint">/ {money(g.target, { cents: false })}{g.kind === "spend_less" ? t("dash.mo") : ""}</span></div>
      <div class="bar"><i style:width="{Math.min(100, g.progress)}%" style:background={g.status === "over" || g.status === "behind" ? "var(--bad)" : undefined}></i></div>
      <p class="sub">{g.detail}</p>
      <div class="row small faint">
        <span>{t("goals.kind." + g.kind)}</span>
        {#if g.due}<span>· {t("goals.by", { date: day(g.due, "long") })}</span>{/if}
        {#if g.per_month}<span>· {t("goals.perMonth", { amount: money(g.per_month, { compact: true }) })}</span>{/if}
        <span class="spacer"></span>
        <button class="btn plain" onclick={() => archive(g, !g.archived)}>{g.archived ? t("goals.unarchive") : t("goals.archive")}</button>
        <button class="btn plain" onclick={() => edit(g)}><Icon name="edit" />{t("edit")}</button>
      </div>
    </section>
  {:else}
    <div class="card empty span2"><EmptyArt kind="target" /><p>{t("goals.none")}</p><p class="faint small">{t("goals.ideas")}</p><button class="btn primary" onclick={() => edit()}>{t("goals.add")}</button></div>
  {/each}
</div>
{/if}

{#if ui.settings.features?.comparisons !== false}
<header class="vh sub-h">
  <h2><Icon name="compare" /> {t("goals.compare")}</h2>
  <span class="spacer"></span>
  <div class="seg" role="group" aria-label={t("goals.period")}>
    {#each PERIODS as p}<button aria-pressed={period === p} onclick={() => (period = p)}>{t("period." + p)}</button>{/each}
  </div>
</header>

{#if cmp}
  {#if !cmp.complete}<p class="warn small">{t("cmp.partial")}</p>{/if}
  <p class="faint small">{day(cmp.now.from)} – {day(cmp.now.to)} {cmp.label} ({day(cmp.then.from)} – {day(cmp.then.to)})</p>
  <div class="grid cols-3">
    {#each [["spent", true], ["income", false], ["net", false]] as [k, down]}
      {@const c = cmp[k as string]}
      <section class="card">
        <header><h3>{t("cmp." + k)}</h3></header>
        <div class="hero num">{money(c.now, { cents: false })}</div>
        <div class="row small"><span class="faint">{t("cmp.then", { amount: money(c.then, { compact: true }) })}</span><span class="spacer"></span><Delta change={c} goodWhenDown={down as boolean} /></div>
      </section>
    {/each}
  </div>
  <section class="card flush">
    <div class="tscroll"><table class="data">
      <thead><tr><th>{t("category")}</th><th class="r">{t("cmp.nowCol")}</th><th class="r">{t("cmp.thenCol")}</th><th class="r">{t("cmp.change")}</th></tr></thead>
      <tbody>
        {#each cmp.categories as c}
          <tr><td><span class="dot" style:background={c.color}></span>{c.name}</td><td class="r num">{money(c.change.now)}</td><td class="r num faint">{money(c.change.then)}</td><td class="r"><Delta change={c.change} goodWhenDown /></td></tr>
        {:else}<tr><td colspan="4" class="faint">{t("noSpending")}</td></tr>{/each}
      </tbody>
    </table></div>
  </section>
{/if}
{/if}

<Sheet bind:open title={draft.id ? draft.name : t("goals.add")}>
  <form onsubmit={save} class="stack">
    <label class="field"><span>{t("goals.type")}</span>
      <select bind:value={draft.kind} disabled={!!draft.id}>{#each KINDS as k}<option value={k}>{t("goals.kind." + k)}</option>{/each}</select></label>
    <p class="faint small">{t("goals.help." + draft.kind)}</p>
    <label class="field"><span>{t("name")}</span><input type="text" bind:value={draft.name} placeholder={t("goals.kind." + draft.kind)} /></label>
    {#if draft.kind === "spend_less"}
      <label class="field"><span>{t("category")}</span><select bind:value={draft.category}><option value="">{t("goals.allSpending")}</option>{#each cats as c}<option value={c.id}>{c.name}</option>{/each}</select></label>
      <label class="row"><input type="checkbox" bind:checked={draft.useCut} /> {t("goals.useCut")}</label>
      {#if draft.useCut}
        <label class="field"><span>{t("goals.cutPct")}</span><input type="number" min="1" max="90" bind:value={draft.cut_pct} /></label>
      {:else}
        <label class="field"><span>{t("goals.monthlyCap")}</span><input type="text" inputmode="decimal" bind:value={draft.target} required /></label>
      {/if}
    {:else if draft.kind === "pay_off"}
      <label class="field"><span>{t("account")}</span><select bind:value={draft.account} disabled={!!draft.id}><option value="">{t("goals.allDebt")}</option>{#each debtAccounts as a}<option value={a.id}>{a.name}</option>{/each}</select></label>
    {:else}
      <label class="field"><span>{t("goals.target")}</span><input type="text" inputmode="decimal" bind:value={draft.target} required /></label>
      {#if draft.kind === "save" || draft.kind === "invest"}
        <label class="field"><span>{t("account")}</span><select bind:value={draft.account}><option value="">{draft.kind === "save" ? t("goals.allCash") : t("goals.allInvest")}</option>{#each saveAccounts as a}<option value={a.id}>{a.name}</option>{/each}</select></label>
      {/if}
    {/if}
    {#if draft.kind !== "spend_less"}
      <label class="field"><span>{t("goals.due")}</span><input type="date" bind:value={draft.due} /></label>
    {/if}
    <footer>{#if draft.id}<button type="button" class="btn danger" onclick={remove}>{t("delete")}</button><span class="spacer"></span>{/if}
      <button type="button" class="btn" onclick={() => (open = false)}>{t("cancel")}</button><button class="btn primary">{t("save")}</button></footer>
  </form>
</Sheet>

<style>
  .goal { display: grid; gap: 8px; }
  .goal.archived { opacity: .6; }
  .goal .row { gap: 8px; align-items: baseline; }
  .sub { margin: 0; font-size: 12px; color: var(--text-2); }
  .small { font-size: 11.5px; }
  .span2 { grid-column: 1 / -1; text-align: center; display: grid; justify-items: center; gap: 6px; }
  .sub-h { margin-top: 26px; }
  .sub-h h2 { display: flex; align-items: center; gap: 8px; margin: 0; font-size: 17px; }
  .flush { padding: 4px 8px; overflow-x: auto; margin-top: 14px; }
  .dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; }
</style>
