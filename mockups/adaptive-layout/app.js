// Mockup only: simulates the app choosing its layout from the window's width and height, and
// switching live as the window is resized. Everything is made up.
{
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

// ---------- breakpoints: the one shared place (web/src/lib/layout.ts and Layout.swift in the app) ----------
// Sizes are dp: CSS px on web, points on iOS.
const BREAKPOINTS = {
  width: { compact: 0, medium: 600, expanded: 840, large: 1200, xlarge: 1600 },
  height: { tiny: 0, compact: 360, medium: 480, expanded: 900 },
  // A narrow, tall window up to this wide is phone-shaped (about 9:16) and gets the phone layout.
  phoneShape: { maxWidth: 840, maxAspect: 0.6 },
  twoPanesFrom: 720,
};
const step = (v, table) => Object.entries(table).reduce((hit, [k, min]) => (v >= min ? k : hit), Object.keys(table)[0]);
function classify(w, h) {
  const wc = step(w, BREAKPOINTS.width), hc = step(h, BREAKPOINTS.height);
  const short = h < BREAKPOINTS.height.medium && w > h;
  const phoneShaped = w < BREAKPOINTS.width.medium || (w / h <= BREAKPOINTS.phoneShape.maxAspect && w < BREAKPOINTS.phoneShape.maxWidth);
  let layout;
  if (short) layout = "short";
  else if (phoneShaped) layout = "phone";
  else if (w < BREAKPOINTS.width.expanded) layout = "medium";
  else if (w < BREAKPOINTS.width.xlarge) layout = "wide";
  else layout = "verywide";
  const nav = layout === "phone" ? "bottom" : layout === "short" || layout === "medium" ? "rail" : "sidebar";
  const panes = layout === "phone" ? 1 : layout === "verywide" ? 3 : w >= BREAKPOINTS.twoPanesFrom ? 2 : 1;
  return { w: wc, h: hc, layout, nav, panes };
}
const LAYOUT_NAME = { phone: "Phone", medium: "Medium", wide: "Wide", verywide: "Very wide", short: "Short" };

// ---------- icons (paths from web/src/components/Icon.svelte) ----------
const P = {
  overview: "M3 10.5 10 4l7 6.5M5 9v7h4v-4h2v4h4V9",
  transactions: "M4 6h12M4 10h12M4 14h8",
  target: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 6.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM10 9.8v.4",
  accounts: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14",
  sparkle: "M10 3l1.6 4.4L16 9l-4.4 1.6L10 15l-1.6-4.4L4 9l4.4-1.6z",
  settings: "M15.73 8.61L17.51 8.86L17.51 11.14L15.73 11.39L15.04 13.07L16.12 14.50L14.50 16.12L13.07 15.04L11.39 15.73L11.14 17.51L8.86 17.51L8.61 15.73L6.93 15.04L5.50 16.12L3.88 14.50L4.96 13.07L4.27 11.39L2.49 11.14L2.49 8.86L4.27 8.61L4.96 6.93L3.88 5.50L5.50 3.88L6.93 4.96L8.61 4.27L8.86 2.49L11.14 2.49L11.39 4.27L13.07 4.96L14.50 3.88L16.12 5.50L15.04 6.93Z M10 7.4a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2z",
  lock: "M6 9V6.5a4 4 0 0 1 8 0V9M4.5 9h11v8h-11z",
  eye: "M2 10s3-5.5 8-5.5S18 10 18 10s-3 5.5-8 5.5S2 10 2 10zm8-2.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
  eyeoff: "M3 3l14 14M8.2 4.8A8 8 0 0 1 10 4.5c5 0 8 5.5 8 5.5a14 14 0 0 1-2.3 2.9M5.1 6.3A13.5 13.5 0 0 0 2 10s3 5.5 8 5.5c1.3 0 2.5-.4 3.5-.9",
  sync: "M15.5 7.5A6 6 0 0 0 4.6 7M4.5 12.5A6 6 0 0 0 15.4 13M15.5 3.5v4h-4M4.5 16.5v-4h4",
  plus: "M10 4v12M4 10h12", back: "M12.5 4.5 7 10l5.5 5.5", close: "M5 5l10 10M15 5 5 15", chevron: "M7.5 4.5 13 10l-5.5 5.5",
  search: "M8.5 3.5a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12.2 12.2 16.5 16.5",
  ask: "M4 5.5A1.5 1.5 0 0 1 5.5 4h9A1.5 1.5 0 0 1 16 5.5v6a1.5 1.5 0 0 1-1.5 1.5H9l-3.5 3v-3h0A1.5 1.5 0 0 1 4 11.5zM8 7.8a2 2 0 1 1 2.6 1.9c-.4.1-.6.4-.6.8M10 11.2v.1",
  info: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 9v4.5M10 6.5v.2",
  bell: "M5.5 13.5V9a4.5 4.5 0 0 1 9 0v4.5l1.5 1.5h-12zM8.5 17h3",
  palette: "M10 3a7 7 0 1 0 0 14c1 0 1.5-.7 1.5-1.5S11 14 11 13.2s.6-1.2 1.4-1.2H14a3 3 0 0 0 3-3C17 5.7 13.9 3 10 3zM6.5 9.5h.01M8.5 6.5h.01M12 6.5h.01",
};
const icon = (n, s = 18) => `<svg class="ico" width="${s}" height="${s}" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${P[n]}"/></svg>`;

// ---------- made-up data ----------
const CATS = {
  housing: ["Housing", "#5e5ce6"], utilities: ["Utilities", "#64d2ff"], groceries: ["Groceries", "#30d158"], transport: ["Transport", "#0a84ff"],
  dining: ["Dining out", "#ff6b3d"], coffee: ["Coffee", "#a2845e"], shopping: ["Shopping", "#bf5af2"], subscriptions: ["Subscriptions", "#7d7aff"],
  fitness: ["Fitness", "#66d4cf"], gifts: ["Gifts & giving", "#e0b400"], income: ["Income", "#30a14e"],
};
const VENDORS = [
  ["Fernwood Market", "groceries", 38, 110], ["Harbor Coffee", "coffee", 4, 9], ["Lantern Thai", "dining", 22, 64], ["Metro Transit", "transport", 2.75, 2.75],
  ["Brightline Power", "utilities", 70, 95], ["Paper Kite Books", "shopping", 12, 48], ["Streamly", "subscriptions", 15.99, 15.99], ["Northside Gym", "fitness", 45, 45],
  ["Juniper Gifts", "gifts", 20, 85], ["Oak & Rye Bakery", "dining", 8, 26],
];
function rng(seed) { return () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const r = rng(21);
const TX = [];
for (let d = 21; d >= 1; d--) {
  const n = 1 + Math.floor(r() * 3);
  for (let i = 0; i < n; i++) {
    const v = VENDORS[Math.floor(r() * VENDORS.length)];
    TX.push({ id: "t" + TX.length, vendor: v[0], cat: v[1], amt: -Math.round((v[2] + r() * (v[3] - v[2])) * 100) / 100, day: d, acct: r() < 0.6 ? "Rewards card" : "Everyday checking", pending: d >= 20 && r() < 0.5 });
  }
  if (d === 1) TX.push({ id: "t" + TX.length, vendor: "Cedar Lane Apartments", cat: "housing", amt: -2092, day: 1, acct: "Everyday checking" });
  if (d === 15 || d === 1) TX.push({ id: "t" + TX.length, vendor: "Brightwave Studio (pay)", cat: "income", amt: 3240, day: d, acct: "Everyday checking" });
}
const ACCTS = [
  { id: "a0", name: "Everyday checking", kind: "Checking", bal: 1810.49, inst: "Willow Credit Union" },
  { id: "a1", name: "High-yield savings", kind: "Savings · emergency fund", bal: 17852.96, inst: "Willow Credit Union" },
  { id: "a2", name: "Rewards card", kind: "Credit card", bal: -1865.19, inst: "Meridian Card" },
  { id: "a3", name: "Brokerage", kind: "Taxable investing", bal: 21393.63, inst: "Lakeshore Invest" },
  { id: "a4", name: "401(k)", kind: "Retirement", bal: 79581.53, inst: "Brightwave Studio plan" },
  { id: "a5", name: "Car", kind: "Asset", bal: 18997.74, inst: "Estimated value" },
];
const BUDGETS = [["groceries", 600], ["dining", 300], ["coffee", 60], ["shopping", 200], ["transport", 120], ["subscriptions", 40], ["fitness", 50], ["gifts", 250]];
const spentBy = (cat) => -TX.filter((t) => t.cat === cat).reduce((s, t) => s + t.amt, 0);
const spent = -TX.filter((t) => t.amt < 0).reduce((s, t) => s + t.amt, 0);

// ---------- state ----------
const state = {
  section: "home", tab: { activity: "transactions", plan: "budgets", wealth: "accounts", insights: "insights" },
  period: "month", hide: false, sheet: null, toast: "",
  sel: { tx: "t3", acct: "a0", set: "general" }, focus: { tx: "list", acct: "list", set: "list" },
  notes: {}, ask: "", q: "", draft: { amount: "", vendor: "", cat: "groceries", note: "" },
  scroll: {}, lastView: "",
};
const SECTIONS = [
  { id: "home", label: "Home", icon: "overview", tabs: [["overview", "Home"]] },
  { id: "activity", label: "Activity", icon: "transactions", tabs: [["spending", "Spending"], ["transactions", "Transactions"]] },
  { id: "plan", label: "Plan", icon: "target", tabs: [["budgets", "Budgets"], ["goals", "Goals"]] },
  { id: "wealth", label: "Wealth", icon: "accounts", tabs: [["accounts", "Accounts"], ["networth", "Net worth"]] },
  { id: "insights", label: "Insights", icon: "sparkle", tabs: [["insights", "Insights"]] },
  { id: "settings", label: "Settings", icon: "settings", tabs: [["settings", "Settings"]] },
];
const sec = () => SECTIONS.find((s) => s.id === state.section);
const view = () => (sec().tabs.length > 1 ? state.tab[state.section] : sec().tabs[0][0]);
const money = (n, c = true) => state.hide ? "$•••••" : (n < 0 ? "−" : "") + "$" + Math.abs(n).toLocaleString("en-US", c ? { minimumFractionDigits: 2, maximumFractionDigits: 2 } : { maximumFractionDigits: 0 });

// ---------- views ----------
const vh = (title, extra = "") => `<div class="vh"><h1>${esc(title)}</h1>${extra}</div>`;
const addBtn = `<button class="btn primary addbtn" data-act="add">${icon("plus", 16)} Add</button>`;
const bars = (rows) => `<div class="bars">${rows.map(([name, val, max, color]) => `<div class="b"><span>${esc(name)}</span><span class="money">${money(val, false)}${max ? ` <span class="faint">of ${money(max, false)}</span>` : ""}</span><div class="t"><i style="width:${Math.min(100, (val / (max || val || 1)) * 100)}%;background:${val > max && max ? "var(--bad)" : color}"></i></div></div>`).join("")}</div>`;
const catRows = () => Object.keys(CATS).filter((c) => c !== "income").map((c) => [CATS[c][0], spentBy(c), 0, CATS[c][1]]).filter((x) => x[1] > 0).sort((a, b) => b[1] - a[1]);
const spark = (pts, color = "var(--s1)") => { const mx = Math.max(...pts), mn = Math.min(...pts); const d = pts.map((p, i) => `${(i / (pts.length - 1)) * 100},${40 - ((p - mn) / (mx - mn || 1)) * 34 - 3}`).join(" "); return `<svg viewBox="0 0 100 40" preserveAspectRatio="none"><polyline points="${d}" fill="none" stroke="${color}" stroke-width="1.5" vector-effect="non-scaling-stroke"/></svg>`; };

function homeView() {
  const per = [["month", "vs last month"], ["year", "vs last year"], ["30", "30 days"], ["90", "3 months"], ["ytd", "This year"]];
  const nw = ACCTS.reduce((s, a) => s + a.bal, 0);
  const kpis = [["Net worth", money(nw, false), "▼ $1,710 this week", "var(--bad)"], ["Spent", money(spent, false), "▼ 5% vs Nov 21", "var(--good)"], ["Still pending", money(-TX.filter((t) => t.pending).reduce((s, t) => s + t.amt, 0), false), "About $" + Math.round(spent + 142).toLocaleString() + " once it clears", "var(--warn)"], ["Card use", "25%", "of $7,500 limit", "var(--good)"]];
  return `<div class="home">${vh("Home", `<div class="periods" role="group" aria-label="Compare">${per.map(([k, l]) => `<button data-period="${k}" aria-pressed="${state.period === k}">${l}</button>`).join("")}</div>${addBtn}`)}
    <div class="kpis">${kpis.map(([l, v, s, c]) => `<div class="card kpi" style="--k:${c}"><small>${l}</small><b>${v}</b><span class="sub">${s}</span></div>`).join("")}</div>
    <div class="cols">
      <section class="card ask"><header><h2>Ask</h2></header><input class="inp" data-bind="ask" data-id="ask" placeholder="Ask anything about your money" value="${esc(state.ask)}"><div class="sugs">${["Why is my spending down?", "What's pending?", "What bills are coming up?", "What are my subscriptions?"].map((s) => `<button data-sug="${esc(s)}">${s}</button>`).join("")}</div></section>
      <section class="card"><header><h2>Spending</h2><button class="btn plain small" data-go="activity:spending">Go deeper ${icon("chevron", 14)}</button></header><p class="headline read">You've spent <b>${money(spent)}</b> in December so far, <span class="good">down 5.1%</span> on the same days of November.</p>${bars(catRows().slice(0, 5))}<p class="faint hint" style="margin-top:10px">Transfers and card payments are left out.</p></section>
      <section class="card"><header><h2>Net worth</h2><button class="btn plain small" data-go="wealth:networth">Go deeper ${icon("chevron", 14)}</button></header><div class="decor">${spark([139.1, 139.6, 139.4, 138.9, 139.0, 138.2, 137.8])}</div><p class="headline read">Net worth is <b>${money(nw)}</b>, <span class="bad">down $1,710.36</span> from a week ago, mostly from rent leaving checking.</p><ul class="list">${ACCTS.slice(0, 4).map((a) => `<li class="setrow"><span>${esc(a.name)}</span><span class="money">${money(a.bal)}</span></li>`).join("")}</ul></section>
      <section class="card"><header><h2>Coming up</h2></header><ul class="list">${[["Streamly", "Dec 23", 15.99], ["Brightline Power", "Dec 28", 84.1], ["Cedar Lane Apartments", "Jan 1", 2092], ["Northside Gym", "Jan 3", 45]].map(([n, d, a]) => `<li class="setrow"><span>${n}<small>${d}</small></span><span class="money">${money(-a)}</span></li>`).join("")}</ul></section>
      <section class="card"><header><h2>Top moves</h2></header><ul class="list">${[["Move $4,000 of savings into your Roth IRA", "You have 6 months of costs in cash; the 2026 limit resets Jan 1."], ["Pay the card in full on the 28th", "Keeps card use under 30% and avoids $31 of interest."], ["Cancel Streamly?", "Not opened since October."]].map(([t, s]) => `<li class="setrow" style="align-items:start;padding:8px 0"><span class="read">${t}<small>${s}</small></span></li>`).join("")}</ul></section>
    </div></div>`;
}

function spendingView() {
  const months = [["Jul", 3410], ["Aug", 3620], ["Sep", 3180], ["Oct", 3550], ["Nov", 3720], ["Dec", spent]];
  const mx = Math.max(...months.map((m) => m[1]));
  return `${vh("Spending", addBtn)}<div class="cols"><section class="card"><header><h2>By month</h2><span class="faint">Dec so far</span></header><div class="chart">${months.map(([m, v], i) => `<div class="c${i === 5 ? " now" : ""}"><i style="height:${(v / mx) * 100}%"></i><span>${m}</span></div>`).join("")}</div></section>
    <section class="card"><header><h2>By category</h2></header>${bars(catRows())}</section></div>`;
}

const initial = (s) => s.replace(/[^A-Za-z]/g, "").slice(0, 1);
const dayLabel = (d) => (d === 21 ? "Today" : d === 20 ? "Yesterday" : `Dec ${d}`);
function txList() {
  const q = state.q.trim().toLowerCase();
  const rows = TX.filter((t) => !q || t.vendor.toLowerCase().includes(q) || CATS[t.cat][0].toLowerCase().includes(q));
  let last = 0, out = "";
  for (const t of rows) {
    if (t.day !== last) { out += `<div class="daysep">${dayLabel(t.day)}</div>`; last = t.day; }
    out += `<button class="txrow" data-tx="${t.id}" aria-current="${state.sel.tx === t.id}"><span class="ti" style="background:${CATS[t.cat][1]}">${initial(t.vendor)}</span><span><span class="nm">${esc(t.vendor)}</span><small>${CATS[t.cat][0]} · ${t.acct}${t.pending ? " · pending" : ""}</small></span><span class="money ${t.amt > 0 ? "good" : ""}">${money(t.amt)}</span></button>`;
  }
  return out || `<div class="empty">No transactions match “${esc(state.q)}”.</div>`;
}
function vendorHistory(t) {
  const same = TX.filter((x) => x.vendor === t.vendor && x.id !== t.id).slice(0, 6);
  const months = [0.6, 0.9, 0.7, 1.1, 0.8, 1].map((f) => Math.abs(t.amt) * f * (same.length + 2));
  const mx = Math.max(...months);
  return `<h3 style="margin-bottom:4px">${esc(t.vendor)}, last 6 months</h3><div class="mini">${months.map((v) => `<i style="height:${(v / mx) * 100}%"></i>`).join("")}</div><p class="faint">About ${money(months.reduce((a, b) => a + b, 0) / 6, false)} a month.</p>
    <h3 style="margin:14px 0 4px">Other visits</h3><ul class="list">${same.map((x) => `<li class="setrow"><span>${dayLabel(x.day)}</span><span class="money">${money(x.amt)}</span></li>`).join("") || `<li class="faint">None this month.</li>`}</ul>`;
}
function txDetail() {
  const t = TX.find((x) => x.id === state.sel.tx);
  if (!t) return `<div class="empty">${icon("transactions", 28)}<b>Pick a transaction</b><span class="faint">Its details show here.</span></div>`;
  const nk = "tx:" + t.id;
  return `<div class="detail-inner"><div class="dhead"><span class="ti" style="background:${CATS[t.cat][1]}">${initial(t.vendor)}</span><div><span class="muted">${esc(t.vendor)}</span><b class="${t.amt > 0 ? "good" : ""}">${money(t.amt)}</b><span class="faint">${dayLabel(t.day)}, 2026 · ${t.acct}${t.pending ? " · pending" : ""}</span></div></div>
    <div class="form">
      <label class="field">Category<select class="inp" data-id="cat-${t.id}">${Object.entries(CATS).map(([k, [n]]) => `<option ${k === t.cat ? "selected" : ""}>${n}</option>`).join("")}</select></label>
      <label class="field">Account<select class="inp"><option>${t.acct}</option></select></label>
      <label class="field full">Note<textarea class="inp" data-bind="notes.${nk}" data-id="note-${t.id}" placeholder="Add a note">${esc(state.notes[nk] ?? "")}</textarea></label>
      <label class="setrow full" style="border:0"><span>Don't count as spending<small>For refunds, reimbursements and transfers.</small></span><input type="checkbox" class="switch"></label>
      <div class="row full" style="flex-wrap:wrap"><button class="btn">Split</button><button class="btn">Apply to all from ${esc(t.vendor)}</button><button class="btn" style="color:var(--bad)">Delete</button></div>
    </div><div class="more-extra card">${vendorHistory(t)}</div></div>`;
}
function transactionsView() {
  const t = TX.find((x) => x.id === state.sel.tx);
  return `<div class="ld has3" data-focus="${state.focus.tx}">
    <div class="pane list" data-scroll="list:tx"><div class="search"><input class="inp" type="search" data-bind="q" data-id="q" placeholder="Search transactions" value="${esc(state.q)}"></div><div data-slot="txlist">${txList()}</div></div>
    <div class="pane detail" data-scroll="detail:tx">${txDetail()}</div>
    <div class="pane extra" data-scroll="extra:tx">${t ? vendorHistory(t) : ""}</div></div>`;
}

function budgetsView() {
  return `${vh("Budgets", `<button class="btn">Fill from averages</button>`)}<div class="cols"><section class="card"><header><h2>December</h2><span class="faint">10 days left</span></header>${bars(BUDGETS.map(([c, b]) => [CATS[c][0], spentBy(c), b, CATS[c][1]]))}</section>
    <section class="card"><header><h2>Without a budget</h2></header>${bars([["Utilities", spentBy("utilities"), 0, CATS.utilities[1]], ["Housing", spentBy("housing"), 0, CATS.housing[1]]])}<p class="faint hint" style="margin-top:10px">Add a budget for anything you spend on regularly.</p></section></div>`;
}
function goalsView() {
  const goals = [["Emergency fund", 17853, 21000], ["Trip to Lisbon", 1240, 3200], ["New laptop", 610, 1800]];
  return `${vh("Goals", `<button class="btn primary">${icon("plus", 16)} New goal</button>`)}<div class="cols">${goals.map(([n, a, b]) => `<section class="card"><header><h2>${n}</h2><span class="faint">${Math.round((a / b) * 100)}%</span></header><b class="money" style="font-size:22px">${money(a, false)}</b> <span class="faint">of ${money(b, false)}</span>${bars([["", a, b, "var(--s1)"]])}</section>`).join("")}</div>`;
}

function acctDetail() {
  const a = ACCTS.find((x) => x.id === state.sel.acct);
  if (!a) return `<div class="empty">Pick an account</div>`;
  const recent = TX.filter((t) => t.acct === a.name).slice(0, 8);
  const act = `<ul class="list">${recent.map((t) => `<li class="setrow"><span>${esc(t.vendor)}<small>${dayLabel(t.day)}</small></span><span class="money">${money(t.amt)}</span></li>`).join("") || `<li class="faint">No activity this month.</li>`}</ul>`;
  return { main: `<div class="detail-inner"><div class="dhead"><div><span class="muted">${esc(a.name)} · ${a.inst}</span><b>${money(a.bal)}</b><span class="faint">${a.kind}</span></div></div><div class="card decor-card"><div class="decor">${spark([a.bal * 0.95, a.bal * 0.97, a.bal * 0.96, a.bal * 1.01, a.bal])}</div><div class="form"><label class="field">Name<input class="inp" data-id="aname-${a.id}" value="${esc(a.name)}"></label><label class="field">Type<select class="inp"><option>${a.kind}</option></select></label></div></div><div class="more-extra card"><h3>Recent activity</h3>${act}</div></div>`, extra: `<h3>Recent activity</h3>${act}` };
}
function accountsView() {
  const d = acctDetail();
  return `<div class="ld has3" data-focus="${state.focus.acct}"><div class="pane list" data-scroll="list:acct">${ACCTS.map((a) => `<button class="txrow" data-acct="${a.id}" aria-current="${state.sel.acct === a.id}"><span class="ti" style="background:var(--s1)">${initial(a.name)}</span><span><span class="nm">${esc(a.name)}</span><small>${a.kind}</small></span><span class="money">${money(a.bal)}</span></button>`).join("")}<button class="btn" style="margin-top:10px;width:100%">${icon("plus", 16)} Add account</button></div>
    <div class="pane detail" data-scroll="detail:acct">${d.main}</div><div class="pane extra">${d.extra}</div></div>`;
}
function networthView() {
  const nw = ACCTS.reduce((s, a) => s + a.bal, 0);
  return `${vh("Net worth")}<div class="cols"><section class="card"><header><h2>Total</h2></header><b class="money" style="font-size:28px">${money(nw)}</b><div class="decor" style="margin-top:10px">${spark([128, 130, 129, 133, 135, 138.5, 137.8])}</div></section><section class="card"><header><h2>By type</h2></header>${bars([["Cash", 19663, 140000, "var(--s1)"], ["Invested", 100975, 140000, "#7a5af5"], ["Things you own", 18998, 140000, "#ac8e68"], ["Owed", 1865, 140000, "var(--bad)"]])}</section></div>`;
}
function insightsView() {
  const items = [["Dining out is up 18%", "Mostly Lantern Thai on weekends. Still under budget."], ["Groceries are steady", "About $520 a month for six months."], ["You could save $31 in card interest", "Pay the full balance on the 28th."], ["Streamly looks unused", "No sign-ins since October, $15.99 a month."], ["Pay landed 2 days early", "Brightwave Studio paid on the 13th."], ["Coffee is your most frequent purchase", "22 visits this month."]];
  return `${vh("Insights")}<div class="cols">${items.map(([t, s]) => `<section class="card"><p class="headline read" style="margin-bottom:4px">${t}</p><p class="muted read">${s}</p></section>`).join("")}</div>`;
}
const SETS = [["general", "General", "settings"], ["appearance", "Appearance", "palette"], ["security", "Security & privacy", "lock"], ["sync", "Sync", "sync"], ["alerts", "Alerts", "bell"]];
function settingsView() {
  const s = SETS.find((x) => x[0] === state.sel.set) ?? SETS[0];
  const body = {
    general: [["Currency", "US dollar"], ["Week starts on", "Monday"], ["Sample data", "On: everything is made up"]],
    appearance: [["Theme", "Match system"], ["Reduce motion", "Match system"], ["Hide amounts on launch", "Off"]],
    security: [["Lock after", "5 minutes"], ["Unlock with Touch ID", "On"], ["Privacy screen", "On"]],
    sync: [["Bank connections", "2 connected"], ["Sync every", "4 hours"]],
    alerts: [["Large purchases", "Over $250"], ["Bills due", "3 days before"]],
  }[s[0]];
  return `<div class="ld" data-focus="${state.focus.set}"><div class="pane list setlist" data-scroll="list:set"><nav>${SETS.map(([k, n, ic]) => `<button class="nav" data-set="${k}" aria-current="${state.sel.set === k ? "page" : "false"}">${icon(ic)}<span>${n}</span></button>`).join("")}</nav></div>
    <div class="pane detail" data-scroll="detail:set"><div class="detail-inner"><h2 style="font-size:20px;margin-bottom:8px">${s[1]}</h2>${body.map(([k, v]) => `<div class="setrow"><span>${k}</span><span class="muted">${v}</span></div>`).join("")}${s[0] === "general" ? `<label class="field" style="margin-top:14px">Your name<input class="inp" data-bind="draft.name" data-id="name" value="${esc(state.draft.name ?? "Sam Rivera")}"></label>` : ""}</div></div></div>`;
}
const VIEWS = { overview: homeView, spending: spendingView, transactions: transactionsView, budgets: budgetsView, goals: goalsView, accounts: accountsView, networth: networthView, insights: insightsView, settings: settingsView };
const LD = { transactions: "tx", accounts: "acct", settings: "set" };

// ---------- shell ----------
function sheetHtml() {
  if (state.sheet !== "add") return "";
  const d = state.draft;
  return `<div class="scrim" data-act="close"></div><div class="sheet" role="dialog" aria-modal="true" aria-label="Add a transaction"><div class="grab"></div><div class="sh"><h2>Add a transaction</h2><button class="icon-btn" data-act="close" aria-label="Close">${icon("close")}</button></div>
    <div class="sb"><label class="field">Amount<input class="inp" inputmode="decimal" data-bind="draft.amount" data-id="d-amt" placeholder="$0.00" value="${esc(d.amount)}"></label>
      <label class="field">Where<input class="inp" data-bind="draft.vendor" data-id="d-vendor" placeholder="Shop or person" value="${esc(d.vendor)}"></label>
      <label class="field">Category<select class="inp" data-bind="draft.cat">${Object.entries(CATS).map(([k, [n]]) => `<option value="${k}" ${k === d.cat ? "selected" : ""}>${n}</option>`).join("")}</select></label>
      <label class="field">Date<input class="inp" value="Dec 21, 2026"></label>
      <label class="field">Note<textarea class="inp" data-bind="draft.note" data-id="d-note" placeholder="Optional">${esc(d.note)}</textarea></label></div>
    <div class="sf"><button class="btn" data-act="close">Cancel</button><button class="btn primary" data-act="save">Add</button></div></div>`;
}
function render() {
  const s = sec(), v = view(), key = LD[v];
  const inDetail = key && state.focus[key] === "detail" && app.dataset.panes === "1";
  const title = inDetail ? "" : s.tabs.length > 1 ? s.tabs.find((t) => t[0] === v)[1] : s.label;
  const enter = state.lastView !== v; state.lastView = v;
  app.dataset.section = s.id;
  const back = `<button class="back" data-act="back">${icon("back", 20)} ${esc(s.tabs.find((t) => t[0] === v)[1])}</button>`;
  app.innerHTML = `
    <aside class="side" aria-label="Sections"><div class="brand">${brandSvg} <span>FluidBudgeting</span></div><nav>${SECTIONS.map((x) => `<button class="nav" data-sec="${x.id}" aria-current="${x.id === s.id ? "page" : "false"}" title="${x.label}">${icon(x.icon)}<span>${x.label}</span></button>`).join("")}</nav>
      <div class="foot"><button class="icon-btn" data-act="hide" title="${state.hide ? "Show amounts" : "Hide amounts"}">${icon(state.hide ? "eyeoff" : "eye")}</button><button class="icon-btn" title="Sync now">${icon("sync")}</button><button class="icon-btn" title="Lock">${icon("lock")}</button></div></aside>
    <main class="main">
      <div class="top${s.tabs.length > 1 && !inDetail ? " has-tabs" : ""}">${inDetail ? back : ""}<h1>${esc(title)}</h1>${s.tabs.length > 1 && !inDetail ? `<div class="tabs" role="tablist">${s.tabs.map(([k, l]) => `<button role="tab" data-tab="${k}" aria-selected="${k === v}">${l}</button>`).join("")}</div>` : ""}${s.tabs.length > 1 ? `<select class="tabsel" aria-label="${s.label}">${s.tabs.map(([k, l]) => `<option value="${k}" ${k === v ? "selected" : ""}>${l}</option>`).join("")}</select>` : ""}<span class="chip warn chipv">Sample data</span>
        <button class="icon-btn" data-act="hide" aria-label="Hide amounts">${icon(state.hide ? "eyeoff" : "eye")}</button>${s.id === "settings" ? "" : `<button class="icon-btn" data-sec="settings" aria-label="Settings">${icon("settings")}</button>`}</div>
      <div class="banner" role="status">${icon("info", 16)}<span class="grow"><b>Sample data.</b> <span class="long">Every number here is made up so you can try the app.</span></span><button class="btn small">Erase and start fresh</button></div>
      ${s.tabs.length > 1 && !inDetail ? `<div class="tabs" role="tablist">${s.tabs.map(([k, l]) => `<button role="tab" data-tab="${k}" aria-selected="${k === v}">${l}</button>`).join("")}</div>` : ""}
      <div class="page${key ? " ldhost" : ""}${enter && !key ? " enter" : ""}" data-scroll="page:${v}">${VIEWS[v]()}</div>
      <button class="fab" data-act="add" aria-label="Add a transaction">${icon("plus", 24)}</button>
    </main>
    <nav class="bottom" aria-label="Sections">${SECTIONS.slice(0, 5).map((x) => `<button data-sec="${x.id}" aria-current="${x.id === s.id ? "page" : "false"}">${icon(x.icon, 22)}<span>${x.label}</span></button>`).join("")}</nav>
    ${sheetHtml()}${state.toast ? `<div class="toast" role="status">${esc(state.toast)}</div>` : ""}`;
  if (enter && key) $$(".pane", app).forEach((p) => p.classList.add("enter"));
  restoreScroll();
}
const brandSvg = `<svg width="22" height="22" viewBox="0 0 40 40" aria-hidden="true"><rect width="40" height="40" rx="10" fill="#1769e0"/><rect x="11" y="16" width="5" height="12" rx="2" fill="#fff"/><rect x="18" y="12" width="5" height="16" rx="2" fill="#fff"/><rect x="25" y="8" width="5" height="20" rx="2" fill="#fff"/><path d="M4 30c6-4 12 2 18-1s10-4 14-2v13H4z" fill="#2ed3a0"/></svg>`;

// Re-render, keeping focus, caret and scroll positions.
function update() {
  const a = document.activeElement, id = app.contains(a) ? a.dataset.id : null;
  const sel = id && "selectionStart" in a ? [a.selectionStart, a.selectionEnd] : null;
  render();
  if (id) { const n = $(`[data-id="${id}"]`, app); if (n) { n.focus({ preventScroll: true }); if (sel) try { n.setSelectionRange(...sel); } catch {} } }
}
function restoreScroll() { $$("[data-scroll]", app).forEach((el) => { const y = state.scroll[el.dataset.scroll]; if (y != null) el.scrollTop = y; }); }

// ---------- app events ----------
const app = $("#app"), frame = $("#frame");
app.addEventListener("scroll", (e) => { const k = e.target.dataset?.scroll; if (k && e.target.offsetParent) state.scroll[k] = e.target.scrollTop; }, true);
app.addEventListener("input", (e) => {
  const b = e.target.dataset.bind; if (!b) return;
  const path = b.split("."); let o = state; while (path.length > 1) { const k = path.shift(); o = o[k] ??= {}; } o[path[0]] = e.target.value;
  if (b === "q") { const slot = $('[data-slot="txlist"]', app); if (slot) slot.innerHTML = txList(); }
});
app.addEventListener("change", (e) => {
  if (e.target.classList.contains("tabsel")) { state.tab[state.section] = e.target.value; update(); }
  else if (e.target.dataset.bind === "draft.cat") state.draft.cat = e.target.value;
});
let toastT;
function toast(msg) { state.toast = msg; update(); clearTimeout(toastT); toastT = setTimeout(() => { state.toast = ""; update(); }, 2200); }
app.addEventListener("click", (e) => {
  const t = e.target.closest("button, .scrim"); if (!t) return;
  const d = t.dataset;
  if (d.sec) { state.section = d.sec; update(); }
  else if (d.tab) { state.tab[state.section] = d.tab; update(); }
  else if (d.go) { const [s, tab] = d.go.split(":"); state.section = s; state.tab[s] = tab; update(); }
  else if (d.period) { state.period = d.period; update(); }
  else if (d.sug) { state.ask = d.sug; update(); }
  else if (d.tx) { state.sel.tx = d.tx; state.focus.tx = "detail"; delete state.scroll["detail:tx"]; update(); }
  else if (d.acct) { state.sel.acct = d.acct; state.focus.acct = "detail"; update(); }
  else if (d.set) { state.sel.set = d.set; state.focus.set = "detail"; update(); }
  else if (d.act === "back") { state.focus[LD[view()]] = "list"; update(); }
  else if (d.act === "hide") { state.hide = !state.hide; update(); }
  else if (d.act === "add") { state.sheet = "add"; update(); setTimeout(() => $('[data-id="d-amt"]', app)?.focus(), 50); }
  else if (d.act === "close") { state.sheet = null; update(); }
  else if (d.act === "save") { state.sheet = null; state.draft = { amount: "", vendor: "", cat: "groceries", note: "" }; toast("Added"); }
});
// Escape closes the sheet; in one pane it also goes back to the list.
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if (state.sheet) { state.sheet = null; update(); }
  else if (app.dataset.panes === "1" && LD[view()] && state.focus[LD[view()]] === "detail") { state.focus[LD[view()]] = "list"; update(); }
});

// ---------- the window: size, layout, keyboard ----------
const PRESETS = [
  ["Phone", 390, 844], ["Phone, sideways", 844, 390], ["Desktop window dragged narrow", 420, 900], ["Foldable, unfolded", 720, 800],
  ["Browser, half screen", 760, 960], ["Tablet, portrait (Slide Over off)", 820, 1180], ["Tablet, landscape", 1180, 820], ["Laptop", 1440, 900],
  ["Short laptop window", 1280, 440], ["Split top/bottom", 1440, 340], ["Very wide (1920)", 1920, 1080], ["Ultrawide", 2560, 1080],
];
const sel = $("#preset");
PRESETS.forEach(([n, w, h], i) => sel.insertAdjacentHTML("beforeend", `<option value="${i}">${n} · ${w}×${h}</option>`));
let W = 1440, H = 900, scale = 1, frozen = false, kbOn = false, cls = {};
const reduceBox = $("#reduce");
const reduced = () => reduceBox.checked;

function fit() {
  if (!frozen) {
    const sw = $("#stage").clientWidth - 24, sh = Math.max(360, innerHeight - 130);
    scale = Math.min(1, sw / W, sh / H);
  }
  frame.style.width = W + "px"; frame.style.height = H + "px"; frame.style.transform = `scale(${scale})`;
  const sz = $("#sizer"); sz.style.width = W * scale + "px"; sz.style.height = H * scale + "px";
}
function setAttrs(c) {
  Object.assign(app.dataset, { w: c.w, h: c.h, layout: c.layout, nav: c.nav, panes: c.panes });
  update(); // the top bar title and back button depend on panes
}
function applyLayout() {
  const c = classify(W, H);
  const changed = c.layout !== cls.layout || c.panes !== cls.panes || c.h !== cls.h || c.nav !== cls.nav || c.w !== cls.w;
  $("#readout").textContent = `${W} × ${H} · ${LAYOUT_NAME[c.layout]}${c.h === "tiny" ? ", very short" : ""} · ${c.nav === "bottom" ? "bottom bar" : c.nav} · ${c.panes} pane${c.panes > 1 ? "s" : ""}`;
  if (!changed) return;
  const big = c.layout !== cls.layout || c.panes !== cls.panes;
  cls = c;
  if (big && !reduced() && document.startViewTransition && app.dataset.layout) document.startViewTransition(() => { setAttrs(c); }); else setAttrs(c);
}
function resize(w, h) { W = Math.round(Math.max(280, Math.min(3840, w))); H = Math.round(Math.max(240, Math.min(2160, h))); fit(); applyLayout(); keyboard(); }

// Drag the edges.
$$(".handle").forEach((hd) => hd.addEventListener("pointerdown", (e) => {
  e.preventDefault(); hd.setPointerCapture(e.pointerId); frozen = true; document.body.classList.add("dragging"); sel.value = "";
  const sx = e.clientX, sy = e.clientY, w0 = W, h0 = H, ax = hd.dataset.drag;
  const mv = (ev) => resize(ax.includes("x") ? w0 + (ev.clientX - sx) / scale : W, ax.includes("y") ? h0 + (ev.clientY - sy) / scale : H);
  const up = () => { hd.removeEventListener("pointermove", mv); frozen = false; document.body.classList.remove("dragging"); fit(); };
  hd.addEventListener("pointermove", mv); hd.addEventListener("pointerup", up, { once: true });
}));
sel.addEventListener("change", () => { const p = PRESETS[+sel.value]; if (p) resize(p[1], p[2]); });
addEventListener("resize", fit);

// Sweep: ultrawide down to phone width, then a short window, then back.
let sweeping = 0;
$("#sweep").addEventListener("click", () => {
  if (sweeping) { cancelAnimationFrame(sweeping); sweeping = 0; frozen = false; fit(); $("#sweep").textContent = "Sweep sizes"; return; }
  const keys = [[2560, 1080], [1440, 900], [960, 900], [700, 900], [380, 820], [380, 820], [900, 820], [1440, 820], [1440, 420], [1440, 320], [1440, 900]];
  const per = 1300, t0 = performance.now(); sel.value = "";
  scale = Math.min(1, ($("#stage").clientWidth - 24) / 2560, Math.max(360, innerHeight - 130) / 1080); frozen = true; $("#sweep").textContent = "Stop";
  const tick = (now) => {
    const t = (now - t0) / per, i = Math.floor(t);
    if (i >= keys.length - 1) { sweeping = 0; frozen = false; resize(1440, 900); $("#sweep").textContent = "Sweep sizes"; return; }
    const f = t - i, e = f < .5 ? 2 * f * f : 1 - (-2 * f + 2) ** 2 / 2;
    resize(keys[i][0] + (keys[i + 1][0] - keys[i][0]) * e, keys[i][1] + (keys[i + 1][1] - keys[i][1]) * e);
    sweeping = requestAnimationFrame(tick);
  };
  sweeping = requestAnimationFrame(tick);
});

// On-screen keyboard: comes up when a field is focused (with the box ticked). The app keeps its
// layout but gives the keyboard's height back from the bottom, and the field stays in view.
const kb = $("#keyboard");
$(".keys", kb).innerHTML = [10, 9, 7].map((n) => `<div>${"<i></i>".repeat(n)}</div>`).join("") + `<div><i></i><i></i><i class="w"></i><i></i></div>`;
function keyboard() {
  const a = document.activeElement;
  const typing = $("#kb").checked && app.contains(a) && (a.tagName === "TEXTAREA" || (a.tagName === "INPUT" && a.type !== "checkbox"));
  const h = typing ? Math.round(Math.min(300, H * (H > W ? 0.36 : 0.5))) : 0;
  frame.style.setProperty("--kb", h + "px"); app.style.setProperty("--kb", h + "px");
  kb.classList.toggle("up", !!h);
  if (h) app.dataset.kb = ""; else delete app.dataset.kb;
  if (h && !kbOn) setTimeout(() => a.scrollIntoView({ block: "nearest" }), 30);
  kbOn = !!h;
}
app.addEventListener("focusin", keyboard);
app.addEventListener("focusout", () => setTimeout(keyboard, 0));
$("#kb").addEventListener("change", keyboard);

// Appearance and motion.
$$("#scheme-seg button").forEach((b) => b.addEventListener("click", () => { $$("#scheme-seg button").forEach((x) => x.setAttribute("aria-pressed", x === b)); frame.dataset.scheme = b.dataset.scheme; }));
reduceBox.checked = matchMedia("(prefers-reduced-motion: reduce)").matches;
const syncReduce = () => document.documentElement.classList.toggle("reduce", reduced());
reduceBox.addEventListener("change", syncReduce); syncReduce();

// Start as a laptop window, or as a phone when the page itself is opened on a phone.
const start = innerWidth < 700 ? PRESETS[0] : PRESETS[7];
sel.value = String(PRESETS.indexOf(start));
resize(start[1], start[2]);
}
