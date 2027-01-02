// Mockup only: simulates adding an account from the banks and account types you already use.
// Everything here is made up. Nothing calls the real app, and nothing here ships.
{
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const screen = $("#screen"), device = $("#device");
const P = {
  overview: "M3 10.5 10 4l7 6.5M5 9v7h4v-4h2v4h4V9", transactions: "M4 6h12M4 10h12M4 14h8",
  target: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 6.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM10 9.8v.4",
  bank: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14", sparkle: "M10 3l1.6 4.4L16 9l-4.4 1.6L10 15l-1.6-4.4L4 9l4.4-1.6z",
  settings: "M10 3.5v2M10 14.5v2M3.5 10h2M14.5 10h2M5.4 5.4l1.4 1.4M13.2 13.2l1.4 1.4M5.4 14.6l1.4-1.4M13.2 6.8l1.4-1.4M10 7.4a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2z",
  sync: "M15.5 7.5A6 6 0 0 0 4.6 7M4.5 12.5A6 6 0 0 0 15.4 13M15.5 3.5v4h-4M4.5 16.5v-4h4",
  piggy: "M4 10a6 4.5 0 0 1 11.5-1.5H17v3h-1.5a6 4.5 0 0 1-2 2.3V16h-2.5v-1.5h-3V16H5.5v-2.5A4.5 4.5 0 0 1 4 10zM8 6.5h3M13 9.5v.2",
  check: "M4.5 10.5 8 14l7.5-8", warn: "M10 3 17.5 16h-15zM10 8v3.5M10 13.8v.2", info: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 9v4.5M10 6.5v.2",
  chevron: "M7.5 4.5 13 10l-5.5 5.5", close: "M5 5l10 10M15 5 5 15", shield: "M10 2.5 16 5v5c0 4-3 6.5-6 7.5-3-1-6-3.5-6-7.5V5z",
  card: "M2.5 5h15v10h-15zM2.5 8.5h15M5.5 12h3", trend: "M3 14l4-4 3 3 7-7M13 6h4v4", plus: "M10 4v12M4 10h12",
  clock: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 6v4l2.5 2", heart: "M10 16s-6-3.6-6-8a3.2 3.2 0 0 1 6-1.6A3.2 3.2 0 0 1 16 8c0 4.4-6 8-6 8z",
  scale: "M10 3v14M5 17h10M3.5 7h13M6 7l-2.5 5h5zM14 7l-2.5 5h5z", search: "M8.5 3.5a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12.2 12.2 16.5 16.5",
  ask: "M4 5h12v8H9l-3 3v-3H4z",
};
const icon = (n, s = 18) => `<svg class="ico" width="${s}" height="${s}" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${P[n] || P.info}"/></svg>`;
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const money = (n) => (n < 0 ? "−" : "") + "$" + Math.abs(Math.round(n)).toLocaleString("en-US");
const SECTIONS = [
  ["Cash", "cash", [["checking", "Checking"], ["savings", "Savings"], ["hysa", "High-yield savings"], ["money_market", "Money market"], ["cd", "CD"], ["cash", "Cash on hand"]]],
  ["Investing", "inv", [["brokerage", "Brokerage"], ["crypto", "Crypto"], ["custodial", "Custodial (UTMA/UGMA)"]]],
  ["Workplace retirement", "ret", [["k401", "401(k)"], ["roth_k401", "Roth 401(k)"], ["b403", "403(b)"], ["b457", "457(b)"], ["tsp", "Thrift Savings Plan"], ["solo_k401", "Solo 401(k)"], ["pension", "Pension"]]],
  ["IRAs", "ret", [["trad_ira", "Traditional IRA"], ["roth_ira", "Roth IRA"], ["rollover_ira", "Rollover IRA"], ["sep_ira", "SEP IRA"], ["simple_ira", "SIMPLE IRA"]]],
  ["Health and education", "ret", [["hsa", "HSA"], ["plan529", "529 college savings"]]],
  ["Property", "prop", [["home", "Home"], ["vehicle", "Vehicle"], ["other_asset", "Other asset"]]],
  ["Debts", "debt", [["credit_card", "Credit card"], ["student_loan", "Student loan"], ["auto_loan", "Auto loan"], ["mortgage", "Mortgage"], ["heloc", "Home equity line"], ["personal_loan", "Personal loan"], ["loc", "Line of credit"], ["bnpl", "Buy now, pay later"], ["medical", "Medical debt"], ["other_debt", "Other debt"]]],
];
const T = {};
for (const [sec, g, list] of SECTIONS) for (const [id, label] of list) T[id] = { id, label, sec, group: g };
const GROUPS = { cash: ["Cash", "--g-cash"], inv: ["Investments", "--g-inv"], ret: ["Retirement and health", "--g-ret"], prop: ["Property", "--g-prop"], debt: ["Debts", "--g-debt"] };
const PROPERTY = ["home", "vehicle", "other_asset", "cash"];
// Banks the app knows about but you don't use yet. Made-up names here; the app uses its real list.
const KNOWN = ["Alder Savings", "Bluewater Bank", "Cobalt Card", "Fernhill Credit Union", "Juniper Brokerage", "Meridian Bank", "Oakline Invest", "Tidewater Loans"];
const BASE = [
  { id: "1", name: "Everyday Checking", bank: "Harbor Bank", type: "checking", bal: 6840, sync: true },
  { id: "2", name: "Rewards Card", bank: "Harbor Bank", type: "credit_card", bal: -1865, sync: true },
  { id: "3", name: "Savings", bank: "Harbor Bank", type: "savings", bal: 9200, sync: true },
  { id: "4", name: "Rainy Day", bank: "Kestrel Online Bank", type: "hysa", bal: 12500, sync: true },
  { id: "5", name: "Japan trip", bank: "Kestrel Online Bank", type: "hysa", bal: 2300, sync: true },
  { id: "6", name: "Brokerage", bank: "Summit Invest", type: "brokerage", bal: 21390 },
  { id: "7", name: "Roth IRA", bank: "Summit Invest", type: "roth_ira", bal: 14200 },
  { id: "8", name: "Car", bank: "", type: "vehicle", bal: 18998 },
];
const S = { data: "some", accounts: BASE.map((a) => ({ ...a })), step: null, draft: null, q: "", fresh: "", checking: false };

// ---------- same rules as crates/core/src/banks.rs ----------
function rank(list) { const n = {}; for (const t of list) n[t] = (n[t] || 0) + 1; return Object.keys(n).sort((a, b) => n[b] - n[a] || a.localeCompare(b)); }
function saved() {
  const m = new Map();
  for (const a of S.accounts) if (a.bank) { const b = m.get(a.bank) || { name: a.bank, n: 0, sync: false, types: [] }; b.n++; b.sync ||= !!a.sync; b.types.push(a.type); m.set(a.bank, b); }
  return [...m.values()].map((b) => ({ ...b, types: rank(b.types) })).sort((a, b) => b.n - a.n || a.name.localeCompare(b.name));
}
const bankOf = (name) => saved().find((b) => b.name === name);

// ---------- the Accounts screen ----------
const NAV = [["overview", "Home"], ["transactions", "Activity"], ["target", "Plan"], ["bank", "Wealth"], ["sparkle", "Insights"]];
function render() {
  const nav = NAV.map(([ic, t]) => `<button class="nav" ${t === "Wealth" ? 'aria-current="page"' : ""}>${icon(ic)}${t}</button>`).join("");
  const groups = Object.keys(GROUPS).map((g) => [g, S.accounts.filter((a) => T[a.type].group === g)]).filter(([, l]) => l.length);
  const body = S.accounts.length ? `<div class="card">${groups.map(([g, l]) => `<section class="grp" aria-label="${GROUPS[g][0]}"><div class="grp-h"><i class="dot" style="background:var(${GROUPS[g][1]})"></i>${GROUPS[g][0]}<span class="money">${money(l.reduce((s, a) => s + a.bal, 0))}</span></div>
    ${l.map((a) => `<div class="row-a${S.fresh === a.id ? " chg" : ""}"><span class="nm">${esc(a.name)} <span class="tchip">${T[a.type].label}</span></span><b class="money">${money(a.bal)}</b><small>${[esc(a.bank), a.sync ? "synced" : ""].filter(Boolean).join(" · ") || "no bank"}</small></div>`).join("")}</section>`).join("")}</div>`
    : `<div class="card empty"><b>No accounts yet</b><p>Add one by hand, or connect a bank in Settings.</p><button class="btn primary" data-act="add">${icon("plus", 16)}Add account</button></div>`;
  screen.innerHTML = `<div class="app"><nav class="side" aria-label="Sections"><span class="brand">FluidBudgeting</span>${nav}</nav>
    <main class="main"><div class="head"><h1>Accounts</h1><button class="btn primary" data-act="add">${icon("plus", 16)}Add account</button></div>${body}</main>
    <nav class="tabbar" aria-label="Sections">${NAV.map(([ic, t]) => `<button ${t === "Wealth" ? 'aria-current="page"' : ""}>${icon(ic, 22)}${t}</button>`).join("")}</nav></div>`;
  if (S.step) sheet();
}

// ---------- the Add account sheet: bank, then type, then details ----------
const mark = (name) => `<span class="bk" aria-hidden="true">${esc(name[0].toUpperCase())}</span>`;
function bankStep() {
  const q = S.q.trim().toLowerCase(), hit = (n) => n.toLowerCase().includes(q);
  const mine = saved().filter((b) => hit(b.name)), names = saved().map((b) => b.name), more = KNOWN.filter((n) => hit(n) && !names.includes(n));
  const exact = [...names, ...KNOWN].some((n) => n.toLowerCase() === q);
  return `<input class="inp" id="bank-q" type="search" value="${esc(S.q)}" placeholder="Search or type a bank" aria-label="Search or type a bank">
    ${mine.length ? `<div><h3 class="lab">Your banks</h3><div class="bks">${mine.map((b) => `<button class="bkr" data-bank="${esc(b.name)}">${mark(b.name)}<span><b>${esc(b.name)}</b><small>${b.n} account${b.n > 1 ? "s" : ""}${b.sync ? " · synced" : ""}</small></span>${icon("chevron", 14)}</button>`).join("")}</div></div>` : ""}
    ${q && !exact ? `<button class="bkr solo" data-bank="${esc(S.q.trim())}"><span class="bk">${icon("plus", 16)}</span><span><b>Use “${esc(S.q.trim())}”</b><small>Saved for next time</small></span>${icon("chevron", 14)}</button>` : ""}
    ${q ? "" : `<button class="bkr solo" data-bank=""><span class="bk">${icon("overview", 16)}</span><span><b>Not at a bank</b><small>A home, a car or cash</small></span>${icon("chevron", 14)}</button>`}
    ${more.length ? `<div><h3 class="lab">${mine.length || q ? "Other banks" : "Pick a bank"}</h3><div class="chips">${more.map((n) => `<button class="chip sm" data-bank="${esc(n)}">${esc(n)}</button>`).join("")}</div></div>` : ""}`;
}
function typeStep() {
  const d = S.draft, b = bankOf(d.bank);
  const chip = (id) => `<button class="chip sm" data-type="${id}" aria-pressed="${d.type === id}">${T[id].label}</button>`;
  if (!d.bank) return `<div><h3 class="lab">What is it?</h3><div class="chips">${PROPERTY.map(chip).join("")}</div></div>`;
  const here = b ? b.types : [], other = rank(S.accounts.map((a) => a.type)).filter((t) => !here.includes(t) && !PROPERTY.includes(t));
  return `${b?.sync ? `<div class="syncd">${icon("sync", 16)}<span><b>${esc(b.name)} is connected.</b> New accounts there usually come in by themselves, so you only need this for one that doesn't sync.</span><button class="btn small" data-act="check" ${S.checking ? "disabled" : ""}>${S.checking ? "Checking…" : "Check now"}</button></div>` : ""}
    ${here.length ? `<div><h3 class="lab">You have these at ${esc(b.name)}</h3><div class="chips">${here.map(chip).join("")}</div></div>` : ""}
    ${other.length ? `<div><h3 class="lab">You use these ${here.length ? "elsewhere" : "already"}</h3><div class="chips">${other.map(chip).join("")}</div></div>` : ""}
    <details ${here.length || other.length ? "" : "open"}><summary>All types</summary>${SECTIONS.map(([sec, , l]) => `<h3 class="lab">${sec}</h3><div class="chips">${l.map(([id]) => chip(id)).join("")}</div>`).join("")}</details>`;
}
function detailStep() {
  const d = S.draft, t = T[d.type];
  return `<div class="picked">${d.bank ? `<button class="bkr" data-step="bank">${mark(d.bank)}<span><small>Bank</small><b>${esc(d.bank)}</b></span><em>Change</em></button>` : ""}<button class="bkr" data-step="type"><span class="bk"><i class="dot" style="background:var(${GROUPS[t.group][1]})"></i></span><span><small>Type</small><b>${t.label}</b></span><em>Change</em></button></div>
    <label class="field"><span>Name</span><input id="f-name" type="text" value="${esc(d.name)}" placeholder="${esc(t.label)}"></label>
    <label class="field"><span>${t.group === "prop" ? "Value today" : t.group === "debt" ? "Amount owed" : "Balance"}</span><input id="f-bal" type="text" inputmode="decimal" value="${esc(d.bal)}" placeholder="0.00"></label>
    <p class="faint">The rest of the form (purpose, interest, contributions, APR) stays as it is today.</p>
    <div class="foot"><button class="btn" data-act="close">Cancel</button><button class="btn primary" data-act="save">Save</button></div>`;
}
function sheet(focus) {
  $$(".sheet, .sheet-scrim", screen).forEach((e) => e.remove());
  const title = { bank: "Where is this account?", type: S.draft.bank || "Not at a bank", detail: "Add account" }[S.step];
  screen.insertAdjacentHTML("beforeend", `<div class="sheet-scrim" data-act="close"></div><div class="sheet still" role="dialog" aria-modal="true" aria-label="${esc(title)}">
    <div class="sh">${S.step === "bank" ? "" : `<button class="btn icon" data-act="back" aria-label="Back">${icon("chevron", 16)}</button>`}<h2>${esc(title)}</h2><button class="btn icon" data-act="close" aria-label="Close">${icon("close", 16)}</button></div>
    ${{ bank: bankStep, type: typeStep, detail: detailStep }[S.step]()}</div>`);
  const sh = $(".sheet", screen);
  (focus ? $(focus, sh) : S.step === "detail" ? $("#f-name", sh) : $(".bkr, .chip", sh))?.focus({ preventScroll: true });
}
function go(step) { S.step = step; sheet(); }
function close() { S.step = null; S.checking = false; $$(".sheet, .sheet-scrim", screen).forEach((e) => e.remove()); $("[data-act=add]", screen)?.focus(); }
function toast(msg) {
  $$(".toast", screen).forEach((t) => t.remove());
  screen.insertAdjacentHTML("beforeend", `<div class="toast" role="status">${icon("check", 16)}${esc(msg)}</div>`);
  const t = $(".toast", screen); setTimeout(() => t.remove(), 3500);
}

// ---------- events ----------
screen.addEventListener("click", (e) => {
  const b = e.target.closest("button, [data-act]"); if (!b) return;
  const d = b.dataset;
  if ("bank" in d) { S.draft.bank = d.bank; if (S.draft.type && PROPERTY.includes(S.draft.type) !== !d.bank) S.draft.type = ""; return go("type"); }
  if (d.type) { S.draft.type = d.type; return go("detail"); }
  if (d.step) return go(d.step);
  if (d.act === "add") { S.draft = { bank: "", type: "", name: "", bal: "" }; S.q = ""; return go("bank"); }
  if (d.act === "close") return close();
  if (d.act === "back") return go(S.step === "detail" ? "type" : "bank");
  if (d.act === "check") { const bank = S.draft.bank; S.checking = true; sheet(); setTimeout(() => { if (!S.checking) return; S.checking = false; if (S.step === "type") sheet(); toast(`No new accounts at ${bank}`); }, 1100); return; }
  if (d.act === "save") {
    const t = T[S.draft.type], n = Math.abs(parseFloat(S.draft.bal.replace(/[$,]/g, "")) || 0), id = String(Date.now());
    const isNew = S.draft.bank && !bankOf(S.draft.bank);
    S.accounts.push({ id, name: S.draft.name.trim() || t.label, bank: S.draft.bank, type: t.id, bal: t.group === "debt" ? -n : n });
    S.fresh = id; S.step = null; render(); S.fresh = ""; $(".chg", screen)?.scrollIntoView({ block: "center" });
    toast(isNew ? `Saved. ${S.draft.bank} is now in your banks` : "Saved");
  }
});
screen.addEventListener("input", (e) => {
  if (e.target.id === "bank-q") { S.q = e.target.value; const at = e.target.selectionStart; sheet("#bank-q"); $("#bank-q", screen).setSelectionRange(at, at); }
  if (e.target.id === "f-name") S.draft.name = e.target.value;
  if (e.target.id === "f-bal") S.draft.bal = e.target.value;
});
screen.addEventListener("keydown", (e) => {
  if (!S.step) return;
  if (e.key === "Escape") return close();
  if (e.key === "Enter" && e.target.id === "bank-q") { e.preventDefault(); if (S.q.trim()) $(".sheet [data-bank]", screen)?.click(); }
  else if (e.key === "Enter" && e.target.matches("#f-name, #f-bal")) $("[data-act=save]", screen).click();
  else if (e.key === "Tab") {
    const f = $$(".sheet button:not(:disabled), .sheet input, .sheet summary", screen).filter((x) => x.offsetParent), i = f.indexOf(document.activeElement);
    if (e.shiftKey ? i <= 0 : i === f.length - 1) { e.preventDefault(); f[e.shiftKey ? f.length - 1 : 0].focus(); }
  }
});
$(".bar").addEventListener("click", (e) => {
  const b = e.target.closest("button"); if (!b) return;
  const d = b.dataset;
  if (d.device) device.dataset.device = d.device;
  if (d.scheme) device.dataset.scheme = d.scheme;
  if (d.data || b.id === "restart") { if (d.data) S.data = d.data; S.accounts = S.data === "some" ? BASE.map((a) => ({ ...a })) : []; S.step = null; render(); }
  if (b.parentElement.classList.contains("seg")) for (const x of b.parentElement.children) x.setAttribute("aria-pressed", x === b);
});
render();
}
