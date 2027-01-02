<script lang="ts">
  import { call } from "../lib/core";
  import { money, day } from "../lib/format";
  import { t } from "../lib/i18n";
  import { ui, refresh, toast } from "../lib/state.svelte";
  import { openExternal } from "../lib/platform";
  import { catalog, baseLimit, CASH, typeLabel, groupColor, type Catalog } from "../lib/acct";
  import Sheet from "../components/Sheet.svelte";
  import Icon from "../components/Icon.svelte";
  import EmptyArt from "../components/EmptyArt.svelte";
  import LineChart from "../components/LineChart.svelte";
  import Expand from "../components/Expand.svelte";

  const GROUPS = ["cash", "investments", "retirement", "property", "debt"];
  const year = new Date().getFullYear();
  const synced = (a: any) => ["simplefin", "snaptrade"].includes(a.source);

  let cat = $state<Catalog | null>(null);
  let nw = $state<any>(null);
  let accounts = $state<any[]>([]);
  let links = $state<any[]>([]);
  let history = $state<any[]>([]);
  let guesses = $state<any[]>([]);
  /** Accounts, values and guesses have all arrived, so a sheet can be filled in. */
  let loaded = $state(false);
  let open = $state(false);
  let picker = $state(false);
  let q = $state("");
  let draft = $state<any>({});
  let reviewOpen = $state(false);
  let review = $state<Record<string, { subtype: string; emergency: boolean }>>({});
  let pickOpen = $state(false);

  catalog().then((c) => (cat = c));
  $effect(() => {
    ui.rev;
    Promise.all([
      call("net_worth").then((r) => (nw = r)),
      call("list", { kind: "account" }).then((a) => (accounts = a)),
      call("account_guesses").then((g) => (guesses = g)),
    ]).then(() => (loaded = true));
    call("list", { kind: "link" }).then((l) => (links = l.sort((a: any, b: any) => a.name.localeCompare(b.name))));
    call("list", { kind: "snapshot" }).then((s) => (history = s.sort((a: any, b: any) => a.id.localeCompare(b.id)).map((h: any) => ({ x: h.id, y: h.assets + h.liabilities }))));
  });

  const value = (id: string) => nw?.accounts.find((a: any) => a.id === id);
  const typeOf = (id: string) => cat?.types.find((x) => x.id === id);
  // The type an account counts as: confirmed, else the core's guess.
  const eff = (a: any) => a.subtype || value(a.id)?.subtype || guesses.find((g) => g.id === a.id)?.subtype || "";
  const groupOf = (a: any) => typeOf(eff(a))?.group ?? (["credit", "loan", "mortgage"].includes(a.kind) ? "debt" : "cash");
  const purposeOf = (a: any) => a.purpose || value(a.id)?.purpose || "";
  const live = $derived(accounts.filter((a) => !a.archived));
  const sections = $derived(cat ? cat.sections.map((s) => [s, cat!.types.filter((x) => x.section === s && (!q.trim() || (t("atype." + x.id) + " " + x.id).toLowerCase().includes(q.trim().toLowerCase())))] as const).filter(([, l]) => l.length) : []);
  const dt = $derived(typeOf(draft.subtype));
  const family = $derived(dt?.limit ?? "");

  // Deep links from Net worth and Advice.
  $effect(() => {
    if (!ui.editAccount || !loaded || !cat) return;
    const id = ui.editAccount;
    ui.editAccount = "";
    if (id === "review") {
      if (guesses.length) openReview();
    }
    else if (id === "emergency") pickOpen = true;
    else {
      const a = accounts.find((x) => x.id === id);
      if (a) edit(a);
    }
  });

  function edit(a?: any) {
    picker = false;
    q = "";
    draft = a
      ? { ...a, subtype: eff(a), purpose: purposeOf(a), balance: (Math.abs(a.balance) / 100).toFixed(2), contribution: ((a.contribution ?? 0) / 100).toFixed(0), credit_limit: a.credit_limit ? (a.credit_limit / 100).toFixed(0) : "", min_payment: a.min_payment ? (a.min_payment / 100).toFixed(0) : "", apr: a.apr || "", due_day: a.due_day || "", apy: a.apy || "", contributed: a.contributed_year === year && a.contributed ? (a.contributed / 100).toFixed(0) : "", contribution_pct: a.contribution_pct || "", match_pct: a.match_pct || "" }
      : { name: "", subtype: "", purpose: "", kind: "checking", currency: ui.currency, balance: "", growth_rate: 0, contribution: "0", credit_limit: "", min_payment: "", apr: "", due_day: "", apy: "", contributed: "", contribution_pct: "", match_pct: "", invested: false, link: "", balance_date: new Date().toISOString().slice(0, 10) };
    if (!a) picker = true;
    open = true;
  }
  function pickType(id: string) {
    draft.subtype = id;
    if (CASH.includes(id) && !draft.purpose) draft.purpose = id === "checking" || id === "cash" ? "spending" : "general";
    if (!CASH.includes(id)) draft.purpose = "";
    if (id === "hysa" && !(Number(draft.apy) >= 1)) draft.apy = "4";
    picker = false;
    q = "";
  }
  async function save(e: Event) {
    e.preventDefault();
    const ty = typeOf(draft.subtype);
    if (!ty) return;
    const debt = ty.group === "debt";
    let bal = Math.round(parseFloat(draft.balance || "0") * 100);
    bal = debt ? -Math.abs(bal) : Math.abs(bal);
    const contributed = Math.round(parseFloat(draft.contributed || "0") * 100) || 0;
    const { kind: _k, ...rest } = draft;
    await call("put", {
      kind: "account",
      value: {
        ...rest,
        kind: ty.kind,
        name: draft.name.trim() || t("atype." + ty.id),
        purpose: CASH.includes(ty.id) ? draft.purpose || "general" : "",
        balance: bal,
        contribution: Math.round(parseFloat(draft.contribution || "0") * 100),
        growth_rate: Number(draft.growth_rate) || 0,
        credit_limit: Math.round(parseFloat(draft.credit_limit || "0") * 100) || 0,
        min_payment: Math.round(parseFloat(draft.min_payment || "0") * 100) || 0,
        apr: Number(draft.apr) || 0,
        apy: Number(draft.apy) || 0,
        contributed,
        contributed_year: contributed ? year : 0,
        contribution_pct: Number(draft.contribution_pct) || 0,
        match_pct: Number(draft.match_pct) || 0,
        invested: !!draft.invested,
        due_day: Math.min(31, Math.max(0, parseInt(draft.due_day || "0", 10) || 0)),
        balance_date: synced(draft) ? draft.balance_date : new Date().toISOString().slice(0, 10),
      },
    });
    // Only one emergency fund at a time is the simplest rule to explain.
    if (draft.purpose === "emergency") for (const o of accounts.filter((x) => x.id !== draft.id && x.purpose === "emergency")) await call("patch", { kind: "account", id: o.id, patch: { purpose: "general" } });
    open = false;
    toast(t("at.saved"));
    refresh();
  }
  async function remove() {
    await call("delete", { kind: "account", id: draft.id });
    open = false;
    toast(t("deleted"));
    refresh();
  }
  function openApp(a: any) {
    const l = links.find((x) => x.id === a.link);
    if (l?.web) openExternal(l.web);
  }
  function openReview() {
    review = {};
    reviewOpen = true;
  }
  // A sync can bring in another account while the sheet is open; choices already made stay.
  $effect(() => {
    if (reviewOpen) for (const g of guesses) review[g.id] ??= { subtype: g.subtype, emergency: g.purpose === "emergency" };
  });
  async function confirmTypes() {
    for (const g of guesses) {
      const r = review[g.id];
      const ty = r && typeOf(r.subtype);
      if (!ty) continue;
      await call("patch", { kind: "account", id: g.id, patch: { subtype: ty.id, kind: ty.kind, purpose: CASH.includes(ty.id) ? (r.emergency ? "emergency" : g.purpose || "general") : "" } });
    }
    reviewOpen = false;
    toast(t("at.sorted"));
    refresh();
  }
  async function makeEmergency(id: string) {
    for (const o of accounts.filter((x) => x.purpose === "emergency" && x.id !== id)) await call("patch", { kind: "account", id: o.id, patch: { purpose: "general" } });
    await call("patch", { kind: "account", id, patch: { purpose: "emergency" } });
    pickOpen = false;
    toast(t("at.isNowEmergency", { name: accounts.find((a) => a.id === id)?.name ?? "" }));
    refresh();
  }
  function detail(a: any): string {
    const bits: string[] = [];
    const s = eff(a);
    const ty = typeOf(s);
    if (a.institution) bits.push(a.institution);
    if (synced(a)) bits.push(t("autoSynced"));
    else if (value(a.id)?.estimated) bits.push(t("estimated", { rate: a.growth_rate }));
    if (CASH.includes(s) && a.apy) bits.push(`${a.apy}% APY`);
    if (ty?.group === "debt" && a.apr) bits.push(`${a.apr}% APR`);
    if (s === "credit_card" && a.credit_limit) bits.push(t("acct.used", { pct: Math.round((Math.abs(a.balance) / a.credit_limit) * 100) }));
    if (s === "hsa" && !a.invested) bits.push(t("at.allCash"));
    if (!a.subtype && s) bits.push(t("at.looksLike", { type: typeLabel(s) }));
    return bits.join(" · ");
  }
</script>

<header class="vh">
  <h1>{t("nav.accounts")}</h1>
  <button class="btn primary" onclick={() => edit()}><Icon name="plus" />{t("addAccount")}</button>
</header>

{#if nw}
  <section class="card top">
    <div class="row wrap">
      <div class="kpi"><span class="label">{t("netWorth")}</span><span class="hero num">{money(nw.net, { cents: false })}</span></div>
      <span class="spacer"></span>
      <div class="kpi"><span class="label">{t("cashLabel")}</span><span class="value num">{money(nw.cash, { compact: true })}</span></div>
      <div class="kpi"><span class="label">{t("investments")}</span><span class="value num">{money(nw.investments, { compact: true })}</span></div>
      <div class="kpi"><span class="label">{t("property")}</span><span class="value num">{money(nw.property, { compact: true })}</span></div>
      <div class="kpi"><span class="label">{t("debts")}</span><span class="value num">{money(nw.liabilities, { compact: true })}</span></div>
    </div>
    <Expand title={t("chart.netWorth")}>{#snippet children(big)}<LineChart points={history} label={t("chart.netWorth")} xfmt={(x) => day(x, big ? "long" : "short")} height={big ? 420 : 140} />{/snippet}</Expand>
  </section>

  {#if guesses.length}
    <div class="notice row" role="status">
      <Icon name="warn" /><span class="grow"><b>{guesses.length === 1 ? t("at.noticeOne") : t("at.notice", { n: guesses.length })}</b> {t("at.noticeBody")}</span>
      <button class="btn" onclick={openReview}>{t("at.review")}</button>
    </div>
  {/if}

  <div class="grid cols-2">
    {#each GROUPS as g}
      {@const list = live.filter((a) => groupOf(a) === g)}
      {#if list.length}
        <section class="card" aria-labelledby="g-{g}">
          <header><h3 id="g-{g}"><i class="dot" style:background={groupColor(g)}></i>{t("nwg." + g)}</h3><span class="num muted">{money(list.reduce((s, a) => s + (value(a.id)?.value ?? 0), 0))}</span></header>
          <ul class="list">
            {#each list as a (a.id)}
              {@const v = value(a.id)}
              <li>
                <button class="grow linkish" onclick={() => edit(a)}>
                  <div class="title">{a.name}
                    {#if a.subtype}<span class="chip">{typeLabel(a.subtype)}</span>{:else}<span class="chip warn"><Icon name="warn" size={11} />{t("at.needs")}</span>{/if}
                    {#if purposeOf(a) === "emergency"}<span class="chip good"><Icon name="shield" size={11} />{t("at.emergency")}</span>{:else if purposeOf(a) === "goal"}<span class="chip"><Icon name="target" size={11} />{t("at.goal")}</span>{/if}
                    {#if a.hidden}<span class="chip">{t("hiddenFromTotals")}</span>{/if}
                  </div>
                  <div class="sub">{detail(a)}</div>
                </button>
                <strong class="num">{money(v?.value ?? a.balance)}</strong>
                {#if a.link}<button class="icon-btn" title={t("openApp")} onclick={() => openApp(a)}><Icon name="open" /></button>{/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    {/each}
  </div>
  {#if !accounts.length}<div class="empty card"><EmptyArt kind="coins" /><p>{t("noAccounts")}</p><button class="btn primary" onclick={() => (ui.view = "settings")}>{t("connectBank")}</button></div>{/if}
{/if}

<Sheet bind:open title={draft.id ? draft.name : t("addAccount")}>
  <form onsubmit={save} class="stack">
    <label class="field"><span>{t("name")}</span><input type="text" bind:value={draft.name} placeholder={dt ? t("atype." + dt.id) : ""} /></label>
    <div class="field"><span>{t("type")}</span>
      <button type="button" class="type-btn" aria-expanded={picker} onclick={() => (picker = !picker)}>
        <i class="dot" style:background={dt ? groupColor(dt.group) : "var(--text-3)"}></i>
        <span class="grow">{dt ? t("atype." + dt.id) : t("at.pick")}</span>
        <span class="faint">{dt ? t("asec." + dt.section) : ""}</span><Icon name="chevron" size={12} />
      </button>
    </div>
    {#if picker}
      <div class="picker">
        <!-- svelte-ignore a11y_autofocus -->
        <input type="search" class="inp" bind:value={q} placeholder={t("at.search")} aria-label={t("at.search")} autofocus onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); const f = sections[0]?.[1][0]; if (f) pickType(f.id); } }} />
        {#each sections as [sec, list] (sec)}
          <div><h4>{t("asec." + sec)}</h4><div class="opts">{#each list as x (x.id)}<button type="button" class="opt" aria-pressed={draft.subtype === x.id} onclick={() => pickType(x.id)}>{t("atype." + x.id)}</button>{/each}</div></div>
        {:else}<p class="faint">{t("at.noMatch")}</p>{/each}
      </div>
    {:else if dt}
      <dl class="facts">
        <dt>{t("at.countsIn")}</dt><dd>{t("nwg." + dt.group)}</dd>
        {#if dt.group !== "debt"}<dt>{t("at.tax")}</dt><dd>{t("taxword." + dt.tax)}</dd><dt>{t("at.spendable")}</dt><dd>{t("accessword." + dt.access)}</dd>{:else}<dt>{t("at.advice")}</dt><dd>{t("at.debtAdvice")}</dd>{/if}
      </dl>
      <label class="field"><span>{dt.group === "property" ? t("valueToday") : t("balance")}</span><input type="text" inputmode="decimal" bind:value={draft.balance} disabled={synced(draft)} /></label>

      {#if CASH.includes(dt.id)}
        <div class="field"><span>{t("at.purpose")}</span>
          <div class="purpose" role="group" aria-label={t("at.purpose")}>
            {#each ["spending", "emergency", "goal", "general"] as p}<button type="button" class="opt" aria-pressed={draft.purpose === p} onclick={() => (draft.purpose = p)}>{t("purpose." + p)}</button>{/each}
          </div>
        </div>
        <label class="field"><span>{t("at.apy")}</span><input type="number" step="0.01" min="0" max="20" bind:value={draft.apy} placeholder="0.01" /></label>
      {/if}

      {#if family && cat}
        <label class="field"><span>{t("at.putIn", { year })}</span><input type="text" inputmode="decimal" bind:value={draft.contributed} placeholder="0" /></label>
        <p class="faint small">{t("at.limitHelp", { year, limit: money(baseLimit(cat, family, year) * 100, { cents: false }), due: family === "ira" || family === "hsa" ? `Apr 15, ${year + 1}` : "Dec 31", next: year + 1, nextLimit: money(baseLimit(cat, family, year + 1) * 100, { cents: false }) })}</p>
      {:else if dt.id === "rollover_ira"}
        <p class="faint small">{t("at.rolloverHelp")}</p>
      {/if}
      {#if family === "work"}
        <div class="grid cols-2">
          <label class="field"><span>{t("at.yourPct")}</span><input type="number" step="0.5" min="0" max="100" bind:value={draft.contribution_pct} /></label>
          <label class="field"><span>{t("at.matchPct")}</span><input type="number" step="0.5" min="0" max="100" bind:value={draft.match_pct} /></label>
        </div>
      {/if}
      {#if dt.id === "hsa"}
        <label class="row"><input class="switch" type="checkbox" bind:checked={draft.invested} /> <span class="grow">{t("at.invested")} <span class="faint small">· {t("at.investedHelp")}</span></span></label>
      {/if}

      {#if dt.group === "debt"}
        <div class="grid cols-3">
          {#if dt.id === "credit_card"}<label class="field"><span>{t("acct.limit")}</span><input type="text" inputmode="decimal" bind:value={draft.credit_limit} /></label>{/if}
          <label class="field"><span>{t("acct.apr")}</span><input type="number" step="0.01" min="0" max="80" bind:value={draft.apr} placeholder={dt.id === "credit_card" ? "22" : dt.id === "mortgage" ? "6.5" : "9"} /></label>
          <label class="field"><span>{t("acct.min")}</span><input type="text" inputmode="decimal" bind:value={draft.min_payment} placeholder={t("acct.auto")} /></label>
          <label class="field"><span>{t("acct.dueDay")}</span><input type="text" inputmode="numeric" bind:value={draft.due_day} /></label>
        </div>
        <p class="faint small">{t("acct.debtHelp")}</p>
      {/if}
      <div class="grid cols-2">
        <label class="field"><span>{t("growthRate")}</span><input type="number" step="0.1" bind:value={draft.growth_rate} /></label>
        <label class="field"><span>{t("contribution")}</span><input type="number" step="1" bind:value={draft.contribution} /></label>
      </div>
      <label class="field"><span>{t("linkedApp")}</span><select bind:value={draft.link}><option value="">{t("none")}</option>{#each links as l}<option value={l.id}>{l.name}</option>{/each}</select></label>
      <label class="row"><input class="switch" type="checkbox" bind:checked={draft.hidden} /> {t("hideFromTotals")}</label>
      <p class="faint small">{t("growthHelp")}</p>
    {/if}
    <footer>{#if draft.id}<button type="button" class="btn danger" onclick={remove}>{t("delete")}</button><span class="spacer"></span>{/if}
      <button type="button" class="btn" onclick={() => (open = false)}>{t("cancel")}</button><button class="btn primary" disabled={!dt}>{t("save")}</button></footer>
  </form>
</Sheet>

<Sheet bind:open={reviewOpen} title={t("at.reviewTitle")}>
  <div class="stack">
    <p class="muted">{t("at.reviewBody")}</p>
    {#each guesses as g (g.id)}
      {#if review[g.id]}
        <div class="rv">
          <div class="row"><b class="grow">{g.name}</b><span class="num">{money(g.value)}</span></div>
          <p class="faint small">{g.institution ? g.institution + " · " : ""}{t("at.guessed", { type: typeLabel(g.subtype), why: g.reason })}</p>
          <select bind:value={review[g.id].subtype} aria-label="{t('type')}: {g.name}">
            {#each cat?.sections ?? [] as sec}<optgroup label={t("asec." + sec)}>{#each cat?.types.filter((x) => x.section === sec) ?? [] as x}<option value={x.id}>{t("atype." + x.id)}</option>{/each}</optgroup>{/each}
          </select>
          {#if CASH.includes(review[g.id].subtype) && review[g.id].subtype !== "checking"}
            <label class="row"><input class="switch" type="checkbox" bind:checked={review[g.id].emergency} /> {t("at.isEmergency")}</label>
          {/if}
        </div>
      {/if}
    {/each}
    <footer><span class="spacer"></span><button type="button" class="btn" onclick={() => (reviewOpen = false)}>{t("at.later")}</button><button class="btn primary" onclick={confirmTypes}>{t("at.confirm", { n: guesses.length })}</button></footer>
  </div>
</Sheet>

<Sheet bind:open={pickOpen} title={t("at.pickEmergency")}>
  <div class="stack">
    <ul class="list">
      {#each live.filter((a) => CASH.includes(eff(a)) && eff(a) !== "checking") as a (a.id)}
        <li><button class="grow linkish" onclick={() => makeEmergency(a.id)}><div class="title">{a.name} <span class="chip">{typeLabel(eff(a))}</span></div><div class="sub">{detail(a)}</div></button><strong class="num">{money(value(a.id)?.value ?? a.balance)}</strong></li>
      {:else}<li class="faint">{t("at.addSavingsFirst")}</li>{/each}
    </ul>
    <footer><span class="spacer"></span><button type="button" class="btn" onclick={() => (pickOpen = false)}>{t("cancel")}</button></footer>
  </div>
</Sheet>

<style>
  .top { margin-bottom: 14px; display: grid; gap: 12px; }
  .top .row { gap: 26px; }
  .linkish { all: unset; display: block; flex: 1; min-width: 0; cursor: default; }
  .linkish:focus-visible { outline: 2px solid var(--accent); border-radius: 4px; }
  .small { font-size: 11.5px; }
  .title .chip { margin-left: 4px; vertical-align: 1px; }
  .chip.warn { background: color-mix(in srgb, var(--warn) 16%, transparent); color: var(--warn); }
  h3 .dot, .dot { display: inline-block; width: 9px; height: 9px; border-radius: 3px; margin-right: 7px; flex: none; }
  .notice { gap: 10px; padding: 10px 14px; margin-bottom: 14px; border-radius: 12px; background: color-mix(in srgb, var(--warn) 12%, transparent); font-size: 13px; }
  .notice :global(svg) { color: var(--warn); flex: none; }
  .type-btn { display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 10px; border-radius: 8px; border: 0.5px solid var(--line-strong); background: var(--card); text-align: left; width: 100%; }
  .type-btn .dot { margin: 0; }
  .picker { display: grid; gap: 8px; }
  .picker h4 { font-size: 12px; color: var(--text-2); margin: 4px 0 6px; font-weight: 600; }
  .opts, .purpose { display: flex; flex-wrap: wrap; gap: 6px; }
  .purpose { display: grid; grid-template-columns: 1fr 1fr; }
  .opt { min-height: 32px; padding: 0 11px; border-radius: 99px; border: 0.5px solid var(--line-strong); background: var(--card); font-size: 13px; }
  .opt[aria-pressed="true"] { background: var(--accent); border-color: var(--accent); color: var(--on-accent); }
  .inp { height: 34px; border-radius: 8px; border: 0.5px solid var(--line-strong); background: var(--card); padding: 0 10px; }
  .facts { display: grid; grid-template-columns: auto 1fr; gap: 3px 12px; margin: 0; padding: 9px 12px; border-radius: 9px; background: var(--card-2); font-size: 12.5px; }
  .facts dt { color: var(--text-3); }
  .facts dd { margin: 0; }
  .rv { display: grid; gap: 6px; padding: 12px; border-radius: 12px; border: 0.5px solid var(--line-strong); }
  .rv select { height: 34px; }
</style>
