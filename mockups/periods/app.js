// Mockup only: simulates spending by month, quarter, year and custom ranges, comparisons between
// periods, and the actions added to Transactions, Budgets and Home. Everything is made up.
{
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const screen = $("#screen"), device = $("#device");
const store = { get(k, d) { try { return localStorage.getItem("fbpr." + k) ?? d; } catch { return d; } }, set(k, v) { try { localStorage.setItem("fbpr." + k, v); } catch {} } };

// ---------- icons (paths from web/src/components/Icon.svelte) ----------
const P = {
  overview: "M3 10.5 10 4l7 6.5M5 9v7h4v-4h2v4h4V9",
  spending: "M10 3v14M6.5 6.5C6.5 5 8 4.5 10 4.5s3.5.8 3.5 2.3-1.6 2-3.5 2.4-3.5 1-3.5 2.6S8 14.5 10 14.5s3.5-.6 3.5-2.2",
  transactions: "M4 6h12M4 10h12M4 14h8", budgets: "M10 3a7 7 0 1 0 7 7h-7z M12 2.5V8h5.5A5.5 5.5 0 0 0 12 2.5z",
  accounts: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14",
  plus: "M10 4v12M4 10h12", search: "M8.5 3.5a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12.2 12.2 16.5 16.5",
  chevron: "M7.5 4.5 13 10l-5.5 5.5", back: "M12.5 4.5 7 10l5.5 5.5", close: "M5 5l10 10M15 5 5 15",
  check: "M4.5 10.5 8 14l7.5-8", warn: "M10 3 17.5 16h-15zM10 8v3.5M10 13.8v.2", import: "M10 3v9M6.5 8.5 10 12l3.5-3.5M4 14v2.5h12V14",
  trash: "M4 6h12M8 6V4h4v2M5.5 6l.8 10.5h7.4L14.5 6", edit: "M12.5 4.5l3 3L8 15H5v-3z", compare: "M4 15V8M8 15V5M12 15v-5M16 15V3",
  calendar: "M4 5h12v11H4zM4 8.5h12M7.5 3v3M12.5 3v3", repeat: "M4 8a5 5 0 0 1 9-3l2 2M16 12a5 5 0 0 1-9 3l-2-2M15 3.5V7h-3.5M5 16.5V13h3.5",
  target: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 6.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z", dots: "M5 10h.01M10 10h.01M15 10h.01",
};
const icon = (n, s = 18) => `<svg class="ico" width="${s}" height="${s}" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${P[n]}"/></svg>`;
const money = (n) => (n < 0 ? "−" : "") + "$" + Math.abs(Math.round(n)).toLocaleString("en-US");
const cents = (n) => (n < 0 ? "−" : "") + "$" + Math.abs(n).toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

// ---------- dates (all UTC, as YYYY-MM-DD strings) ----------
const TODAY = "2026-12-06";
const D = (s) => new Date(s + "T00:00:00Z");
const S = (d) => d.toISOString().slice(0, 10);
const addDays = (s, n) => { const d = D(s); d.setUTCDate(d.getUTCDate() + n); return S(d); };
const addMonths = (s, n) => { const d = D(s.slice(0, 8) + "01"); d.setUTCMonth(d.getUTCMonth() + n); return S(d); };
const endOfMonth = (s) => addDays(addMonths(s, 1), -1);
const days = (a, b) => Math.round((D(b) - D(a)) / 864e5) + 1;
const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTH = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const mi = (s) => +s.slice(5, 7) - 1;
const short = (s) => `${MON[mi(s)]} ${+s.slice(8)}`;
const longDay = (s) => D(s).toLocaleDateString("en-US", { weekday: "long", month: "long", day: "numeric", timeZone: "UTC" });

// ---------- categories (ids, names and colours from crates/core default_categories) ----------
const CATS = [
  ["housing", "Housing", "Essentials", "#5e5ce6"], ["utilities", "Utilities", "Essentials", "#64d2ff"], ["groceries", "Groceries", "Essentials", "#30d158"],
  ["transport", "Transport", "Essentials", "#0a84ff"], ["fuel", "Fuel", "Essentials", "#ff9f0a"], ["insurance", "Insurance", "Essentials", "#8e8e93"],
  ["health", "Health", "Essentials", "#ff375f"], ["home", "Home & repairs", "Essentials", "#ac8e68", 1], ["childcare", "Childcare & kids", "Essentials", "#ffb340", 1],
  ["dining", "Dining out", "Lifestyle", "#ff6b3d"], ["coffee", "Coffee", "Lifestyle", "#a2845e"], ["shopping", "Shopping", "Lifestyle", "#bf5af2"],
  ["entertainment", "Entertainment", "Lifestyle", "#ff2d55"], ["subscriptions", "Subscriptions", "Lifestyle", "#7d7aff"], ["travel", "Travel", "Lifestyle", "#40c8e0"],
  ["personal", "Personal care", "Lifestyle", "#ff8fab"], ["pets", "Pets", "Lifestyle", "#c69c6d"], ["fitness", "Fitness", "Lifestyle", "#66d4cf", 1],
  ["education", "Education", "Growth", "#32ade6"], ["gifts", "Gifts & giving", "Growth", "#ffd60a"],
  ["taxes", "Taxes", "Obligations", "#636366"], ["fees", "Fees", "Obligations", "#ff453a"], ["legal", "Legal", "Obligations", "#8e6cef", 1],
  ["government", "Government & licenses", "Obligations", "#5a7d9a", 1], ["debt", "Loan payments", "Obligations", "#d0544c", 1],
  ["other", "Other", "Other", "#98989d"], ["income", "Income", "Income", "#30d158"],
].map(([id, name, group, color, isNew]) => ({ id, name, group, color, isNew: !!isNew }));
const C = Object.fromEntries(CATS.map((c) => [c.id, c]));
const SPEND_CATS = CATS.filter((c) => c.id !== "income");
const ACCTS = { chk: "Everyday checking", card: "Rewards card", sav: "High-yield savings" };

// ---------- made-up data ----------
function rng(seed) { return () => { seed |= 0; seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
let TX = [], BUDGETS = {}, ROLL = {}, seq = 0;
function makeData(kind) {
  const r = rng(7), tx = [], pick = (a) => a[Math.floor(r() * a.length)], amt = (lo, hi) => Math.round((lo + r() * (hi - lo)) * 100) / 100;
  const add = (date, payee, cat, amount, acct = "card", extra = {}) => { if (date <= TODAY) tx.push({ id: "t" + ++seq, date, payee, cat, amount, acct, note: "", excluded: false, ...extra }); };
  const start = kind === "new" ? "2026-10-26" : "2025-01-01";
  for (let m = start.slice(0, 8) + "01"; m <= TODAY; m = addMonths(m, 1)) {
    const y = +m.slice(0, 4), mo = mi(m), dim = days(m, endOfMonth(m)), d = (n) => addDays(m, Math.min(n, dim) - 1);
    const inRange = (s) => s >= start;
    const A = (day, ...a) => { const s = d(day); if (inRange(s)) add(s, ...a); };
    const pay = y === 2026 ? 2810 : 2650;
    A(1, "Brightwater Apartments", "housing", -1850, "chk"); A(15, "Northgate Payroll", "income", pay, "chk"); A(28, "Northgate Payroll", "income", pay, "chk");
    A(9, "City Power & Light", "utilities", -amt(70, mo < 2 || mo > 5 ? 150 : 110), "chk"); A(12, "Fibrelink Internet", "utilities", -65, "chk");
    A(20, "Harbor Mutual Insurance", "insurance", -164, "chk"); A(5, "Lumen Student Loans", "debt", -310, "chk");
    A(3, "Streamly", "subscriptions", -15.49); A(3, "Tunebox", "subscriptions", -11.99); A(18, "Cloudvault", "subscriptions", -2.99);
    A(2, "Peak Climbing Gym", "fitness", -62); A(1, "Little Oaks Daycare", "childcare", y === 2026 && mo >= 8 ? -1240 : -1180, "chk");
    for (let i = 0; i < 7 + Math.floor(r() * 3); i++) A(1 + Math.floor(r() * dim), pick(["Greenleaf Market", "FreshCo", "Corner Grocer", "Saver's Foods"]), "groceries", -amt(28, 135));
    const eat = mo === 11 ? 11 : 7;
    for (let i = 0; i < eat + Math.floor(r() * 4); i++) A(1 + Math.floor(r() * dim), pick(["Lucky Noodle", "Taqueria Sol", "Bramble Bistro", "Slice House", "Pho 88"]), "dining", -amt(16, 72));
    for (let i = 0; i < 9 + Math.floor(r() * 6); i++) A(1 + Math.floor(r() * dim), pick(["Driftwood Coffee", "Bean & Leaf"]), "coffee", -amt(4, 7.5));
    for (let i = 0; i < 3; i++) A(1 + Math.floor(r() * dim), pick(["Fuelstop", "Quickgas"]), "fuel", -amt(34, 58));
    for (let i = 0; i < (mo === 10 || mo === 11 ? 7 : 3); i++) A(1 + Math.floor(r() * dim), pick(["Marketplace Online", "Cotton & Co", "Gadget Barn"]), "shopping", -amt(18, mo === 11 ? 190 : 120));
    A(1 + Math.floor(r() * dim), pick(["Cinema 9", "Bowl-a-Rama", "Arena Tickets"]), "entertainment", -amt(20, 95));
    if (r() < .5) A(1 + Math.floor(r() * dim), "Paws & Claws", "pets", -amt(25, 80));
    if (r() < .4) A(1 + Math.floor(r() * dim), "Hilltop Hardware", "home", -amt(15, 140));
    if (r() < .5) A(1 + Math.floor(r() * dim), "Studio Cuts", "personal", -amt(28, 55));
    if (r() < .35) A(1 + Math.floor(r() * dim), "Lakeside Clinic", "health", -amt(25, 180));
    if (mo === 11) for (let i = 0; i < 4; i++) A(4 + i * 5, pick(["Toy Harbor", "Paper & Ribbon", "Kindness Fund"]), "gifts", -amt(30, 160));
    if (y === 2025 && mo === 7) { A(10, "Skyway Airlines", "travel", -684); A(14, "Seaside Inn", "travel", -912); }
    if (y === 2026 && mo === 5) { A(6, "Skyway Airlines", "travel", -742); A(9, "Mountain Lodge", "travel", -1036); }
    if (mo === 3) A(14, "IRS USATAXPYMT", "taxes", y === 2026 ? -1240 : -880, "chk");
    if (y === 2026 && mo === 2) A(18, "Reyes & Park Law Firm", "legal", -450, "chk");
    if (y === 2026 && mo === 8) A(22, "Main St Notary", "legal", -25);
    if (y === 2026 && mo === 4) A(11, "State DMV", "government", -82);
    if (y === 2026 && mo === 6) A(7, "US Passport Agency", "government", -165);
    if (y === 2025 && mo === 9) A(7, "County of Travis Permit", "government", -60);
    if (y === 2025 && mo === 2) A(3, "Valley Plumbing", "home", -320, "chk");
    if (r() < .3) A(1 + Math.floor(r() * dim), "Overdraft fee", "fees", -35, "chk");
  }
  // A few the app couldn't sort, to review.
  add("2026-12-04", "SQ *MKT STALL 22", "other", -18.5); add("2026-12-02", "PAYPAL *JLEE", "other", -40); add("2026-11-29", "POS 88213 ELM", "other", -12.75);
  // Sorted by an older version that didn't know these yet: "Sort everything again" fixes them.
  for (const t of tx) {
    t.orig = t.cat;
    if (t.date < "2026-01-01" && t.cat === "fitness") { t.cat = "health"; t.learned = "fitness"; }
    if (t.date < "2026-01-01" && t.cat === "childcare") { t.cat = "education"; t.learned = "childcare"; }
    if (t.payee.startsWith("SQ *MKT")) t.learned = "groceries";
  }
  // Two the person sorted by hand.
  for (const t of tx.filter((t) => t.payee === "Bowl-a-Rama").slice(0, 2)) { t.cat = "gifts"; t.userSet = true; }
  TX = tx.sort((a, b) => (a.date < b.date ? 1 : -1));
  BUDGETS = kind === "new" ? {} : { groceries: 650, dining: 380, coffee: 60, shopping: 300, entertainment: 80, fuel: 150, gifts: 250 };
  ROLL = {};
}

// ---------- state ----------
const st = {
  data: store.get("data", "full"), view: store.get("view", "spending"),
  gran: store.get("gran", "month"), anchor: store.get("anchor", TODAY), cfrom: store.get("cfrom", "2026-09-01"), cto: store.get("cto", "2026-11-30"),
  cmp: store.get("cmp", "prev"), cmpAnchor: "2025-11-01", sort: "amount",
  q: "", fcat: "", facct: "", review: false, sel: new Set(), budgetMonth: TODAY.slice(0, 8) + "01",
};
const save = () => ["data", "view", "gran", "anchor", "cfrom", "cto", "cmp"].forEach((k) => store.set(k, st[k]));

// ---------- periods ----------
function period(gran = st.gran, anchor = st.anchor) {
  if (gran === "custom") return { from: st.cfrom, to: st.cto };
  if (gran === "month") return { from: anchor.slice(0, 8) + "01", to: endOfMonth(anchor) };
  if (gran === "quarter") { const q = Math.floor(mi(anchor) / 3); const f = `${anchor.slice(0, 4)}-${String(q * 3 + 1).padStart(2, "0")}-01`; return { from: f, to: endOfMonth(addMonths(f, 2)) }; }
  return { from: anchor.slice(0, 4) + "-01-01", to: anchor.slice(0, 4) + "-12-31" };
}
const clip = (p) => ({ ...p, to: p.to > TODAY ? TODAY : p.to, partial: p.to > TODAY && p.from <= TODAY });
function label(p, gran = st.gran) {
  const y = p.from.slice(0, 4);
  if (gran === "month") return `${MONTH[mi(p.from)]} ${y}`;
  if (gran === "quarter") return `Q${Math.floor(mi(p.from) / 3) + 1} ${y}`;
  if (gran === "year") return y;
  const sameY = p.from.slice(0, 4) === p.to.slice(0, 4);
  return `${short(p.from)}${sameY ? "" : ", " + p.from.slice(0, 4)} – ${short(p.to)}, ${p.to.slice(0, 4)}`;
}
const step = { month: 1, quarter: 3, year: 12 };
function shift(p, months) {
  if (st.gran === "custom") {
    if (Math.abs(months) === 12) { const y = (d) => String(+d.slice(0, 4) + months / 12) + d.slice(4); return { from: y(p.from), to: y(p.to) }; }
    const n = days(p.from, p.to) * Math.sign(months); return { from: addDays(p.from, n), to: addDays(p.to, n) };
  }
  const f = addMonths(p.from, months); return { from: f, to: endOfMonth(addMonths(p.to, months)) };
}
// The period we compare with, cut to the same number of days when the current one is still under way.
function comparison(cur) {
  const raw = period(), c = clip(raw), len = days(c.from, c.to);
  const cut = (p) => ({ from: p.from, to: c.partial ? addDays(p.from, len - 1) : p.to });
  const back = st.gran === "custom" ? -1 : -step[st.gran];
  if (st.cmp === "none") return null;
  if (st.cmp === "prev") { const p = cut(shift(raw, back)); return { list: [p], label: st.gran === "custom" ? "the " + days(raw.from, raw.to) + " days before" : label(p).replace(/ \d{4}$/, (m) => (p.from.slice(0, 4) === raw.from.slice(0, 4) ? "" : m)), short: shortCmp(p) }; }
  if (st.cmp === "yoy") { const p = cut(shift(raw, -12)); return { list: [p], label: (st.gran === "custom" ? "the same days in " + p.from.slice(0, 4) : label(p, st.gran)), short: shortCmp(p) }; }
  if (st.cmp === "avg") { const list = [1, 2, 3].map((k) => cut(shift(raw, back * k))); return { list, label: "your average of the 3 before", short: "3-period avg" }; }
  const p = cut(period(st.gran === "custom" ? "month" : st.gran, st.cmpAnchor)); return { list: [p], label: label(p, st.gran === "custom" ? "month" : st.gran), short: shortCmp(p) };
}
function shortCmp(p) { return st.gran === "year" ? p.from.slice(0, 4) : st.gran === "month" ? `${MON[mi(p.from)]} ${p.from.slice(2, 4)}` : st.gran === "quarter" ? `Q${Math.floor(mi(p.from) / 3) + 1} ${p.from.slice(2, 4)}` : short(p.from) + "–" + short(p.to); }
const minDate = () => TX.length ? TX[TX.length - 1].date : TODAY;

// ---------- sums ----------
function parts(t) { return t.splits ? t.splits.map((s) => ({ cat: s.cat, amount: s.amount })) : [{ cat: t.cat, amount: t.amount }]; }
function sum(from, to) {
  const out = { spent: 0, income: 0, cats: {}, n: 0, byMonth: {}, byDay: {} };
  for (const t of TX) {
    if (t.date < from || t.date > to || t.excluded) continue;
    out.n++;
    for (const p of parts(t)) {
      if (p.cat === "income") { out.income += p.amount; continue; }
      const v = -p.amount; out.spent += v; out.cats[p.cat] = (out.cats[p.cat] || 0) + v;
      const m = t.date.slice(0, 7); out.byMonth[m] = (out.byMonth[m] || 0) + v; out.byDay[t.date] = (out.byDay[t.date] || 0) + v;
    }
  }
  return out;
}
function avgSum(list) {
  const all = list.map((p) => sum(p.from, p.to)), n = all.length, out = { spent: 0, income: 0, cats: {}, n: 0 };
  for (const s of all) { out.spent += s.spent / n; out.income += s.income / n; out.n += s.n / n; for (const k in s.cats) out.cats[k] = (out.cats[k] || 0) + s.cats[k] / n; }
  return out;
}
const avg3 = (cat, monthStart) => { let t = 0; for (let k = 1; k <= 3; k++) { const f = addMonths(monthStart, -k); t += sum(f, endOfMonth(f)).cats[cat] || 0; } return Math.round(t / 3 / 10) * 10; };

function delta(now, was, { inc = false, pctOnly = false } = {}) {
  if (was == null) return "";
  const d = now - was, pc = was ? Math.round((d / was) * 100) : null;
  if (Math.abs(d) < 1) return `<span class="d flat">same</span>`;
  const cls = d > 0 ? "up" : "down", arrow = d > 0 ? "▲" : "▼";
  return `<span class="d ${inc ? "inc " : ""}${cls}">${arrow} ${pctOnly ? "" : money(Math.abs(d))}${pc != null && Math.abs(pc) < 1000 ? (pctOnly ? "" : " · ") + Math.abs(pc) + "%" : pctOnly ? money(Math.abs(d)) : ""}</span>`;
}

// ---------- shell ----------
const NAV = [["overview", "Home"], ["spending", "Spending"], ["transactions", "Transactions"], ["budgets", "Budgets"], ["accounts", "Accounts"]];
function render() {
  save();
  const phone = device.dataset.device === "phone" || device.clientWidth < 760;
  screen.innerHTML = `<div class="app">
    <nav class="side" aria-label="Sections"><span class="brand">FluidBudgeting</span>
      ${NAV.map(([id, n]) => `<button class="nav" data-go="${id}" ${st.view === id ? 'aria-current="page" style="background:var(--accent-soft)"' : ""}>${icon(id === "overview" ? "overview" : id)}${n}</button>`).join("")}
    </nav>
    <main class="main in" id="main">${st.data === "loading" ? loading() : VIEWS[st.view]()}</main>
    <nav class="tabbar" aria-label="Sections">${NAV.map(([id, n]) => `<button data-go="${id}" ${st.view === id ? 'aria-current="page"' : ""}>${icon(id)}<span>${n}</span></button>`).join("")}</nav>
    <button class="fab" data-act="add" aria-label="Add transaction">${icon("plus", 24)}</button>
  </div>`;
  if (st.view === "spending" && st.data !== "loading") drawChart();
  if (phone) {}
}
function loading() {
  return `<div class="head"><h1>${NAV.find((n) => n[0] === st.view)[1]}</h1></div>
    <div class="stats">${"<div class='card stat'><div class='skel' style='height:12px;width:50%'></div><div class='skel' style='height:24px;margin-top:8px'></div></div>".repeat(4)}</div>
    <div class="card"><div class="skel" style="height:200px"></div></div>`;
}
function pbar({ compact = false, monthOnly = false } = {}) {
  const raw = period(), canNext = raw.to < TODAY, canPrev = raw.from > minDate();
  const g = monthOnly ? "" : `<div class="seg" role="group" aria-label="Period length">${["month", "quarter", "year", "custom"].map((k) => `<button data-gran="${k}" aria-pressed="${st.gran === k}">${k[0].toUpperCase() + k.slice(1)}</button>`).join("")}</div>`;
  const cmp = compact ? "" : `<label class="vs">vs <select id="cmp" class="sel" aria-label="Compare with">
      <option value="prev" ${st.cmp === "prev" ? "selected" : ""}>Previous ${st.gran === "custom" ? "period" : st.gran}</option>
      <option value="yoy" ${st.cmp === "yoy" ? "selected" : ""}>Same ${st.gran === "custom" ? "days" : st.gran} last year</option>
      <option value="avg" ${st.cmp === "avg" ? "selected" : ""}>Average of last 3</option>
      <option value="pick" ${st.cmp === "pick" ? "selected" : ""}>Pick a ${st.gran === "year" ? "year" : st.gran === "quarter" ? "quarter" : "month"}…</option>
      <option value="none" ${st.cmp === "none" ? "selected" : ""}>Nothing</option></select></label>`;
  return `<div class="pbar">${g}
    <div class="pnav"><button data-act="prev" aria-label="Previous" ${canPrev ? "" : "disabled"}>${icon("back", 16)}</button>
      <button class="plabel" data-act="jump" aria-label="Choose period">${esc(label(raw))}${raw.to > TODAY && raw.from <= TODAY ? " <span class='faint'>so far</span>" : ""}</button>
      <button data-act="next" aria-label="Next" ${canNext ? "" : "disabled"}>${icon("chevron", 16)}</button></div>${cmp}</div>`;
}

// ---------- Spending ----------
function spending() {
  const p = clip(period()), now = sum(p.from, p.to), cmp = comparison(), was = cmp ? (cmp.list.length > 1 ? avgSum(cmp.list) : sum(cmp.list[0].from, cmp.list[0].to)) : null;
  const head = `<div class="head"><h1>Spending</h1>${pbar()}</div>`;
  if (!now.n) return head + `<div class="card empty"><svg class="ill" viewBox="0 0 120 84" aria-hidden="true"><rect x="30" y="8" width="60" height="70" rx="6" fill="var(--track)"/><path d="M42 26h36M42 38h36M42 50h20" stroke="var(--line-strong)" stroke-width="4" stroke-linecap="round"/></svg>
    <b>Nothing recorded for ${esc(label(period()))}</b><p>Your history starts ${esc(longDay(minDate()))}. Import an older statement to see earlier periods.</p>
    <div class="row2"><button class="btn" data-act="today">Go to this ${st.gran === "custom" ? "month" : st.gran}</button><button class="btn primary">${icon("import")}Import a statement</button></div></div>`;
  const net = now.income - now.spent, wnet = was ? was.income - was.spent : null, rate = now.income ? Math.round((net / now.income) * 100) : 0, wrate = was && was.income ? Math.round((wnet / was.income) * 100) : null;
  let line = `You spent <span class="money">${money(now.spent)}</span> ${p.partial ? "so far " : ""}in ${esc(label(period()))}`;
  if (was) { const d = now.spent - was.spent; line += Math.abs(d) < 1 ? `, the same as ${esc(cmp.label)}.` : `, <span class="${d < 0 ? "less" : "more"}">${money(Math.abs(d))} ${d < 0 ? "less" : "more"}</span> than ${esc(cmp.label)}.`; } else line += ".";
  const note = p.partial && was && st.cmp !== "pick" ? `<p class="sub-note">${esc(label(period()))} is under way, so it's compared with the same ${days(p.from, p.to)} days${cmp.list.length === 1 ? " (" + short(cmp.list[0].from) + "–" + short(cmp.list[0].to) + ")" : ""}.</p>` : "";
  const pick = st.cmp === "pick" ? `<div class="cmp-pick" style="margin-bottom:12px"><span class="faint">Compare with</span><div class="pbar"><div class="pnav"><button data-act="cprev" aria-label="Earlier">${icon("back", 16)}</button><span class="plabel" style="display:grid;place-items:center">${esc(cmp.label)}</span><button data-act="cnext" aria-label="Later">${icon("chevron", 16)}</button></div></div></div>` : "";
  const keys = Object.keys({ ...now.cats, ...(was ? was.cats : {}) }).filter((k) => (now.cats[k] || 0) > 0.5 || (was && was.cats[k] > 0.5));
  const rows = keys.map((k) => ({ k, a: now.cats[k] || 0, b: was ? was.cats[k] || 0 : null }));
  rows.sort(st.sort === "change" && was ? (x, y) => Math.abs(y.a - y.b) - Math.abs(x.a - x.b) : (x, y) => y.a - x.a);
  const max = Math.max(...rows.map((r) => Math.max(r.a, r.b || 0)), 1);
  return head + `<p class="headline">${line}</p>${note}${pick}
    <div class="stats">
      <div class="card stat"><small>Spent</small><b class="money">${money(now.spent)}</b>${delta(now.spent, was?.spent)}</div>
      <div class="card stat"><small>Income</small><b class="money">${money(now.income)}</b>${delta(now.income, was?.income, { inc: true })}</div>
      <div class="card stat"><small>Saved</small><b class="money" style="color:${net < 0 ? "var(--bad)" : "inherit"}">${money(net)}</b>${wnet == null ? "" : delta(net, wnet, { inc: true })}</div>
      <div class="card stat"><small>Savings rate</small><b>${rate}%</b>${wrate == null ? "" : `<span class="d ${rate >= wrate ? "inc up" : "inc down"}">${rate === wrate ? "same" : (rate > wrate ? "▲ " : "▼ ") + Math.abs(rate - wrate) + " points"}</span>`}</div>
    </div>
    <section class="card" style="margin-bottom:12px"><div class="ch"><h3>${chartMode() === "days" ? "Spending through the period, day by day" : "Spending by month"}</h3>
      <div class="leg"><span><i></i>${esc(label(period()))}</span>${was ? `<span><i class="${chartMode() === "days" ? "dash" : "was"}"></i>${esc(cmp.short)}</span>` : ""}</div></div>
      <div class="fig" id="fig"><svg id="chart" role="img" aria-label="Spending chart"></svg></div></section>
    <section class="card"><div class="ch"><h3>By category</h3><span class="faint">Click one to act on it</span></div>
      <div style="overflow-x:auto"><table class="ctab"><thead><tr><th>Category</th>
        <th><button data-sort="amount" aria-pressed="${st.sort === "amount"}">${esc(shortLabel())}</button></th>
        ${was ? `<th class="hide-n">${esc(cmp.short)}</th><th><button data-sort="change" aria-pressed="${st.sort === "change"}">Change</button></th>` : ""}</tr></thead>
      <tbody>${rows.map((r) => `<tr class="cr" data-cat="${r.k}" tabindex="0"><td><span class="cn"><i style="background:${C[r.k].color}"></i>${esc(C[r.k].name)}${C[r.k].isNew ? ' <span class="new-tag">new</span>' : ""}</span>
          <span class="mbar"><b style="width:${(r.a / max) * 100}%;background:${C[r.k].color}"></b>${r.b != null ? `<u style="left:${(r.b / max) * 100}%"></u>` : ""}</span></td>
        <td class="money">${money(r.a)}</td>${was ? `<td class="hide-n money faint">${money(r.b)}</td><td>${r.b ? delta(r.a, r.b) : r.a ? '<span class="d up">new</span>' : '<span class="d down">none</span>'}</td>` : ""}</tr>`).join("")}</tbody></table></div></section>`;
}
const shortLabel = () => { const p = period(); return st.gran === "custom" ? "This range" : shortCmp(p); };
const chartMode = () => { const p = period(); return days(p.from, p.to) <= 62 ? "days" : "months"; };
let roChart = null;
function drawChart() {
  const svg = $("#chart"); if (!svg) return;
  const draw = () => {
    if (svg.clientWidth < 80 || svg.clientHeight < 80) return;
    const W = svg.clientWidth, H = svg.clientHeight, pad = { l: 44, r: 8, t: 10, b: 22 }, iw = W - pad.l - pad.r, ih = H - pad.t - pad.b, narrow = W < 520;
    const raw = period(), p = clip(raw), cmp = comparison();
    let g = "";
    if (chartMode() === "days") {
      const n = days(raw.from, raw.to), cum = (from, to, len) => { const s = sum(from, to).byDay; let c = 0; return Array.from({ length: len }, (_, i) => { const d = addDays(from, i); if (d > to) return null; c += s[d] || 0; return c; }); };
      const a = cum(raw.from, p.to, n), b = cmp && cmp.list.length === 1 ? cum(cmp.list[0].from, st.gran === "month" ? endOfMonth(cmp.list[0].from) : addDays(cmp.list[0].from, n - 1), n) : null;
      const max = Math.max(...a.filter((v) => v != null), ...(b || []).filter((v) => v != null), 1) * 1.08, x = (i) => pad.l + (iw * i) / Math.max(n - 1, 1), y = (v) => pad.t + ih - (v / max) * ih;
      for (let k = 0; k <= 3; k++) { const v = (max / 3) * k; g += `<line class="grid-l" x1="${pad.l}" x2="${W - pad.r}" y1="${y(v)}" y2="${y(v)}"/><text x="${pad.l - 6}" y="${y(v) + 4}" text-anchor="end">${money(v / 1000 >= 1 ? Math.round(v / 100) * 100 : v).replace(/,?000$/, "k").replace(/,(\d)00$/, ".$1k")}</text>`; }
      const path = (arr) => arr.map((v, i) => (v == null ? "" : `${i && arr[i - 1] != null ? "L" : "M"}${x(i).toFixed(1)},${y(v).toFixed(1)}`)).join("");
      if (b) g += `<path class="ln-was" d="${path(b)}"/>`;
      g += `<path class="ln-now" d="${path(a)}"/>`;
      const li = a.reduce((m, v, i) => (v != null ? i : m), 0); g += `<circle cx="${x(li)}" cy="${y(a[li])}" r="4" fill="var(--accent)"/>`;
      const ticks = narrow ? [0, n - 1] : [0, 7, 14, 21, n - 1].filter((i) => i < n);
      for (const i of ticks) g += `<text x="${x(i)}" y="${H - 4}" text-anchor="${i === 0 ? "start" : i === n - 1 ? "end" : "middle"}">${short(addDays(raw.from, i))}</text>`;
    } else {
      const months = []; for (let m = raw.from.slice(0, 8) + "01"; m <= raw.to; m = addMonths(m, 1)) months.push(m);
      const cmpStart = cmp && cmp.list.length === 1 ? cmp.list[0].from.slice(0, 8) + "01" : null;
      const vals = months.map((m, i) => { const e = endOfMonth(m) > TODAY ? TODAY : endOfMonth(m); const now = m > TODAY ? null : sum(m, e).spent; let was = null;
        if (cmp) { if (cmpStart) { const cm = addMonths(cmpStart, i), ce = p.partial && m === TODAY.slice(0, 8) + "01" ? addDays(cm, days(m, TODAY) - 1) : endOfMonth(cm); was = sum(cm, ce).spent; } else was = avgSum(cmp.list.map((pp) => { const cm = addMonths(pp.from.slice(0, 8) + "01", i); return { from: cm, to: endOfMonth(cm) }; })).spent; }
        return { m, now, was }; });
      const max = Math.max(...vals.map((v) => Math.max(v.now || 0, v.was || 0)), 1) * 1.1, bw = iw / months.length, y = (v) => pad.t + ih - (v / max) * ih;
      for (let k = 0; k <= 3; k++) { const v = (max / 3) * k; g += `<line class="grid-l" x1="${pad.l}" x2="${W - pad.r}" y1="${y(v)}" y2="${y(v)}"/><text x="${pad.l - 6}" y="${y(v) + 4}" text-anchor="end">$${(v / 1000).toFixed(1)}k</text>`; }
      vals.forEach((v, i) => { const x0 = pad.l + i * bw, w = Math.min(bw * 0.36, 26), cx = x0 + bw / 2;
        g += `<g data-month="${v.m}" style="cursor:pointer">${v.was != null ? `<rect class="bar-was" x="${cx - w - 1}" y="${y(v.was)}" width="${w}" height="${Math.max(ih + pad.t - y(v.was), 1)}" rx="3"/>` : ""}
          ${v.now != null ? `<rect class="bar-now" x="${v.was != null ? cx + 1 : cx - w / 2}" y="${y(v.now)}" width="${w}" height="${Math.max(ih + pad.t - y(v.now), 1)}" rx="3"/>` : ""}
          <rect class="hit" x="${x0}" y="${pad.t}" width="${bw}" height="${ih}" data-tip="${MONTH[mi(v.m)]} ${v.m.slice(0, 4)}: ${v.now == null ? "not yet" : money(v.now)}${v.was != null ? " · was " + money(v.was) : ""}"/>
          ${!narrow || i % 3 === 0 ? `<text x="${cx}" y="${H - 4}" text-anchor="middle">${MON[mi(v.m)]}${months.length > 12 && mi(v.m) === 0 ? " " + v.m.slice(2, 4) : ""}</text>` : ""}</g>`; });
    }
    svg.innerHTML = g;
  };
  roChart?.disconnect(); roChart = new ResizeObserver(draw); roChart.observe(svg); draw();
}

// ---------- category sheet ----------
function catSheet(id) {
  const c = C[id], p = clip(period()), now = sum(p.from, p.to), months = [];
  for (let k = 11; k >= 0; k--) { const m = addMonths(TODAY.slice(0, 8) + "01", -k); months.push({ m, v: sum(m, endOfMonth(m)).cats[id] || 0 }); }
  const mx = Math.max(...months.map((m) => m.v), 1), avg = avg3(id, TODAY.slice(0, 8) + "01");
  const vend = {}; for (const t of TX) if (t.date >= p.from && t.date <= p.to && !t.excluded) for (const pt of parts(t)) if (pt.cat === id) vend[t.payee] = (vend[t.payee] || 0) - pt.amount;
  const vl = Object.entries(vend).sort((a, b) => b[1] - a[1]).slice(0, 5), n = TX.filter((t) => t.date >= p.from && t.date <= p.to && parts(t).some((x) => x.cat === id)).length;
  sheet(`<h2><span class="dot" style="background:${c.color};width:10px;height:10px;border-radius:3px;display:inline-block;margin-right:8px"></span>${esc(c.name)}</h2>
    <p class="muted"><b class="money">${money(now.cats[id] || 0)}</b> in ${esc(label(period()))}${p.partial ? " so far" : ""} · ${n} transaction${n === 1 ? "" : "s"}</p>
    <div><div class="minibars">${months.map((m) => `<i class="${m.m >= p.from.slice(0, 8) + "01" && m.m <= p.to ? "on" : ""}" style="height:${(m.v / mx) * 100}%" title="${MONTH[mi(m.m)]}: ${money(m.v)}"></i>`).join("")}</div>
      <div class="mlab"><span>${MON[mi(months[0].m)]} ${months[0].m.slice(2, 4)}</span><span>Last 12 months · avg ${money(months.reduce((a, m) => a + m.v, 0) / 12)}/mo</span><span>${MON[mi(TODAY)]}</span></div></div>
    ${vl.length ? `<table class="mini-t" style="width:100%;font-size:13px">${vl.map(([v, a]) => `<tr><td>${esc(v)}</td><td class="money" style="text-align:right">${money(a)}</td></tr>`).join("")}</table>` : ""}
    <div class="acts" style="display:grid;gap:8px">
      <button class="btn primary" data-act="cat-tx" data-cat="${id}">${icon("transactions")}See ${n} transaction${n === 1 ? "" : "s"}</button>
      ${id === "other" ? "" : BUDGETS[id] ? `<button class="btn" data-act="go-budget">${icon("target")}Budget is ${money(BUDGETS[id])}/mo · change it</button>` : `<button class="btn" data-act="set-budget" data-cat="${id}" data-v="${avg || 50}">${icon("target")}Set a ${money(avg || 50)}/mo budget (your 3-month average)</button>`}
    </div>`);
}

// ---------- Transactions ----------
function transactions() {
  const p = clip(period()), q = st.q.toLowerCase();
  const list = TX.filter((t) => t.date >= p.from && t.date <= p.to && (!st.fcat || parts(t).some((x) => x.cat === st.fcat)) && (!st.facct || t.acct === st.facct) && (!st.review || t.cat === "other") && (!q || (t.payee + " " + t.note + " " + C[t.cat].name).toLowerCase().includes(q)));
  const review = TX.filter((t) => t.cat === "other").length, out = list.filter((t) => t.amount < 0 && !t.excluded).reduce((a, t) => a - t.amount, 0), inn = list.filter((t) => t.amount > 0 && !t.excluded).reduce((a, t) => a + t.amount, 0);
  const byDay = {}; for (const t of list) (byDay[t.date] ||= []).push(t);
  const selT = TX.filter((t) => st.sel.has(t.id)), selSum = selT.reduce((a, t) => a + t.amount, 0);
  return `<div class="head"><h1>Transactions</h1><div class="row2" style="display:flex;gap:8px"><button class="btn" data-act="resort">${icon("repeat")}Sort all again</button><button class="btn">${icon("import")}Import</button><button class="btn primary add" data-act="add">${icon("plus")}Add<span class="kbd" style="color:inherit;border-color:rgba(255,255,255,.5)">N</span></button></div></div>
    <div class="filters">${pbar({ compact: true })}</div>
    <div class="filters"><label class="search">${icon("search", 16)}<input id="q" type="search" placeholder="Search payee, note or category  /" value="${esc(st.q)}" aria-label="Search"></label>
      <select class="sel" id="fcat" aria-label="Category"><option value="">All categories</option>${SPEND_CATS.concat([C.income]).map((c) => `<option value="${c.id}" ${st.fcat === c.id ? "selected" : ""}>${esc(c.name)}</option>`).join("")}</select>
      <select class="sel" id="facct" aria-label="Account"><option value="">All accounts</option>${Object.entries(ACCTS).map(([k, v]) => `<option value="${k}" ${st.facct === k ? "selected" : ""}>${v}</option>`).join("")}</select>
      <button class="fchip" data-act="review" aria-pressed="${st.review}">Needs a category${review ? ` <span class="n">${review}</span>` : ""}</button>
      ${st.fcat || st.facct || st.review || st.q ? `<button class="btn plain small" data-act="clear-f">Clear filters</button>` : ""}</div>
    <p class="sumline">${list.length} transaction${list.length === 1 ? "" : "s"} · <span class="money">${cents(out)}</span> out · <span class="money">${cents(inn)}</span> in</p>
    <section class="card" style="padding-top:6px">${list.length ? Object.entries(byDay).map(([d, ts]) => `<div class="day-h"><span>${esc(longDay(d))}</span><span class="money">${cents(ts.reduce((a, t) => a + (t.excluded ? 0 : t.amount), 0))}</span></div>
      ${ts.map((t) => { const split = !!t.splits; const cat = split ? null : C[t.cat];
        return `<div class="trow ${st.sel.has(t.id) ? "sel" : ""} ${t.excluded ? "ex" : ""}"><input type="checkbox" data-sel="${t.id}" ${st.sel.has(t.id) ? "checked" : ""} aria-label="Select ${esc(t.payee)}">
          <button class="tb" data-edit="${t.id}"><span>${esc(t.payee)}</span><small>${esc(ACCTS[t.acct])}${t.note ? " · " + esc(t.note) : ""}${t.excluded ? " · not counted" : ""}</small></button>
          <button class="catpill ${t.cat === "other" ? "need" : ""}" data-edit="${t.id}">${split ? `<i style="background:var(--text-3)"></i>Split · ${t.splits.length}` : `<i style="background:${cat.color}"></i>${t.cat === "other" ? "Pick a category" : esc(cat.name)}`}</button>
          <span class="amt money ${t.amount > 0 ? "in" : ""}">${t.amount > 0 ? "+" : ""}${cents(t.amount)}</span></div>`; }).join("")}`).join("")
      : `<div class="empty"><b>No transactions match</b><p>Try another period or clear the filters.</p></div>`}</section>
    ${st.sel.size ? `<div class="bulk"><b>${st.sel.size} selected · <span class="money">${cents(selSum)}</span></b>
      <button class="btn small" data-act="bulk-cat">Set category</button><button class="btn small" data-act="bulk-ex">Don't count as spending</button>
      <button class="btn small danger" data-act="bulk-del" style="color:var(--bad)">${icon("trash", 14)}Delete</button><button class="btn plain small" data-act="bulk-clear">Clear</button></div>` : ""}`;
}
function catGrid(selected, attr = "data-pick") {
  const groups = [...new Set(CATS.map((c) => c.group))];
  return `<div class="catgrid">${groups.map((g) => `<h4>${g}</h4>${CATS.filter((c) => c.group === g).map((c) => `<button class="chip" ${attr}="${c.id}" aria-pressed="${selected === c.id}"><i style="background:${c.color}"></i>${esc(c.name)}</button>`).join("")}`).join("")}</div>`;
}
let draft = null;
function editSheet(id) {
  const t = id ? TX.find((x) => x.id === id) : null;
  draft = t ? JSON.parse(JSON.stringify(t)) : { id: null, date: TODAY, payee: "", cat: "", amount: 0, acct: "card", note: "", excluded: false };
  draft.vendorRule = false; renderEdit(!t);
}
function renderEdit(isNew) {
  const d = draft, others = TX.filter((x) => x.payee === d.payee && x.id !== d.id).length;
  const splitLeft = d.splits ? Math.round((d.amount - d.splits.reduce((a, s) => a + s.amount, 0)) * 100) / 100 : 0;
  sheet(`<h2>${isNew ? "Add a transaction" : "Edit transaction"}</h2>
    <label class="field">Amount<input class="amt-in" id="e-amt" inputmode="decimal" value="${d.amount ? Math.abs(d.amount).toFixed(2) : ""}" placeholder="0.00"></label>
    <div class="seg" role="group" aria-label="Money in or out"><button data-dir="out" aria-pressed="${d.amount <= 0}">Money out</button><button data-dir="in" aria-pressed="${d.amount > 0}">Money in</button></div>
    <label class="field">Payee<input id="e-payee" value="${esc(d.payee)}" placeholder="Who you paid"></label>
    <div class="g2" style="display:grid;grid-template-columns:1fr 1fr;gap:10px"><label class="field">Date<input id="e-date" type="date" value="${d.date}" max="${TODAY}"></label>
      <label class="field">Account<select id="e-acct">${Object.entries(ACCTS).map(([k, v]) => `<option value="${k}" ${d.acct === k ? "selected" : ""}>${v}</option>`).join("")}</select></label></div>
    ${d.splits ? `<div class="split"><span class="faint">Split across categories</span>${d.splits.map((s, i) => `<div class="sr"><select class="sel" data-scat="${i}" style="height:40px">${CATS.map((c) => `<option value="${c.id}" ${s.cat === c.id ? "selected" : ""}>${esc(c.name)}</option>`).join("")}</select><input class="inp" data-samt="${i}" value="${Math.abs(s.amount).toFixed(2)}" inputmode="decimal"><button class="btn small" data-act="split-rm" data-i="${i}" aria-label="Remove">${icon("close", 14)}</button></div>`).join("")}
        <div style="display:flex;justify-content:space-between;align-items:center"><button class="btn plain small" data-act="split-add">${icon("plus", 14)}Add a line</button><span class="split-left ${splitLeft ? "" : "faint"}" style="${splitLeft ? "color:var(--warn)" : ""}">${splitLeft ? cents(Math.abs(splitLeft)) + " left to assign" : "All assigned"}</span></div>
        <button class="btn plain small" data-act="split-off">Don't split</button></div>`
      : `<div><span class="faint">Category</span>${catGrid(d.cat)}</div><button class="btn plain small" data-act="split-on" style="justify-self:start">Split across categories</button>`}
    ${!isNew && others && !d.splits ? `<label class="line"><span>Use this category for all ${others + 1} from ${esc(d.payee)}<small>Past and future</small></span><input type="checkbox" class="switch" id="e-rule" ${d.vendorRule ? "checked" : ""}></label>` : ""}
    <label class="line"><span>Don't count as spending<small>For refunds you're owed, moves between your own accounts, and the like</small></span><input type="checkbox" class="switch" id="e-ex" ${d.excluded ? "checked" : ""}></label>
    <label class="field">Note<input id="e-note" value="${esc(d.note)}" placeholder="Optional"></label>
    <div class="acts"><button class="btn primary" data-act="e-save">${isNew ? "Add" : "Save"}</button>${isNew ? "" : `<button class="btn danger" data-act="e-del" style="color:var(--bad)">${icon("trash", 14)}Delete</button>`}</div>`, { isNew });
}
function readDraft() {
  const v = parseFloat(($("#e-amt")?.value || "0").replace(/[^0-9.]/g, "")) || 0, dir = $('[data-dir="in"]')?.getAttribute("aria-pressed") === "true" ? 1 : -1;
  Object.assign(draft, { amount: dir * v, payee: $("#e-payee").value.trim(), date: $("#e-date").value || TODAY, acct: $("#e-acct").value, note: $("#e-note").value.trim(), excluded: $("#e-ex").checked, vendorRule: !!$("#e-rule")?.checked });
  if (draft.splits) draft.splits = draft.splits.map((s, i) => ({ cat: $(`[data-scat="${i}"]`).value, amount: dir * (parseFloat($(`[data-samt="${i}"]`).value) || 0) }));
}

// ---------- Sort everything again ----------
let resortMode = "keep";
function resortMoves(mode) {
  const m = {}, changes = [];
  for (const t of TX) {
    if (t.splits) continue;
    const after = mode === "fresh" ? t.learned || t.orig : t.userSet ? t.cat : t.learned || t.cat;
    if (after === t.cat) continue;
    changes.push([t, after]); const k = t.cat + ">" + after; (m[k] ||= { from: t.cat, to: after, n: 0, amt: 0 }); m[k].n++; m[k].amt += Math.abs(t.amount);
  }
  return { changes, moves: Object.values(m).sort((a, b) => b.n - a.n) };
}
function resortSheet() {
  const { changes, moves } = resortMoves(resortMode), mine = TX.filter((t) => t.userSet).length;
  sheet(`<h2>Sort all transactions again</h2>
    <p class="muted">Runs categorization over all ${TX.length.toLocaleString()} transactions from ${esc(longDay(minDate()))}, using everything the app knows now, including companies and categories added since they were imported.</p>
    <div style="display:grid;gap:8px">
      <button class="chip" data-resort="keep" aria-pressed="${resortMode === "keep"}" style="justify-content:flex-start;text-align:left;padding:10px 14px;border-radius:12px;min-height:58px"><span><b>Keep my choices</b><br><small style="opacity:.8">Only re-sort what the app picked. Vendors you moved and categories you set stay.</small></span></button>
      <button class="chip" data-resort="fresh" aria-pressed="${resortMode === "fresh"}" style="justify-content:flex-start;text-align:left;padding:10px 14px;border-radius:12px;min-height:58px"><span><b>Start fresh</b><br><small style="opacity:.8">Also forget ${mine ? mine + " choice" + (mine === 1 ? "" : "s") + " you made" : "any choices you made"} and let the app sort everything.</small></span></button>
    </div>
    <div><div class="ch" style="margin:4px 0"><h3>${changes.length ? `${changes.length} transaction${changes.length === 1 ? "" : "s"} will move` : "Nothing would change"}</h3></div>
      ${moves.length ? `<table class="mini-t" style="width:100%;font-size:13px">${moves.map((x) => `<tr><td><span class="catpill"><i style="background:${C[x.from].color}"></i>${esc(C[x.from].name)}</span> → <span class="catpill"><i style="background:${C[x.to].color}"></i>${esc(C[x.to].name)}</span></td><td style="text-align:right;white-space:nowrap">${x.n} · <span class="money">${money(x.amt)}</span></td></tr>`).join("")}</table>` : `<p class="faint">Everything is already where the app would put it.</p>`}</div>
    <div class="acts"><button class="btn primary" data-act="resort-go" ${changes.length ? "" : "disabled"}>Move ${changes.length}</button><button class="btn" data-act="close">Cancel</button></div>
    <p class="faint">You can undo this right after. Also in Settings › Data.</p>`);
}

// ---------- Budgets ----------
function budgets() {
  const m = st.budgetMonth, e = endOfMonth(m), cur = m === TODAY.slice(0, 8) + "01", end = cur ? TODAY : e, s = sum(m, end);
  const ids = Object.keys(BUDGETS), budgeted = ids.reduce((a, k) => a + BUDGETS[k] + (ROLL[k] ? ROLL[k] : 0), 0), spentB = ids.reduce((a, k) => a + (s.cats[k] || 0), 0), left = budgeted - spentB;
  const dleft = cur ? days(TODAY, e) : 0, frac = cur ? days(m, TODAY) / days(m, e) : 1;
  const unb = Object.entries(s.cats).filter(([k, v]) => !BUDGETS[k] && v > 5 && !["housing", "income", "other"].includes(k)).sort((a, b) => b[1] - a[1]);
  const canNext = m < TODAY.slice(0, 8) + "01";
  return `<div class="head"><h1>Budgets</h1><div class="pnav"><button data-act="bprev" aria-label="Previous month">${icon("back", 16)}</button><span class="plabel" style="display:grid;place-items:center">${MONTH[mi(m)]} ${m.slice(0, 4)}</span><button data-act="bnext" aria-label="Next month" ${canNext ? "" : "disabled"}>${icon("chevron", 16)}</button></div></div>
    ${ids.length ? `<div class="bsum"><div class="card stat"><small>Budgeted</small><b class="money">${money(budgeted)}</b></div><div class="card stat"><small>Spent</small><b class="money">${money(spentB)}</b></div>
      <div class="card stat"><small>Left</small><b class="money" style="color:${left < 0 ? "var(--bad)" : "var(--good)"}">${money(left)}</b></div>
      <div class="card stat"><small>${cur ? `${dleft} day${dleft === 1 ? "" : "s"} left` : "Month closed"}</small><b style="font-size:16px">${cur ? (left > 0 ? `${money(left / Math.max(dleft, 1))} a day keeps you on track` : "Over budget: move money from another") : left >= 0 ? `You came in ${money(left)} under` : `You went ${money(-left)} over`}</b></div></div>
    <section class="card"><div class="ch"><h3>${ids.length} budgets</h3><button class="btn small" data-act="b-fill">Set all to your 3-month averages</button></div>
      ${ids.map((k) => { const lim = BUDGETS[k] + (ROLL[k] || 0), sp = s.cats[k] || 0, pc = Math.min(sp / lim, 1.2), avg = avg3(k, m), pace = cur && sp > lim * frac * 1.25 && sp > lim * 0.4;
        return `<div class="brow"><div><span class="nm"><i style="background:${C[k].color}"></i>${esc(C[k].name)}</span><small>${sp > lim ? `<span class="over">${money(sp - lim)} over</span>` : `${money(lim - sp)} left`}${ROLL[k] ? ` · includes ${money(ROLL[k])} rolled over` : ""}${pace && sp <= lim ? " · ahead of pace" : ""}</small></div>
          <div class="bar-c"><div class="bt"><b style="width:${pc * 100 / 1.2}%;background:${sp > lim ? "var(--bad)" : pace ? "var(--warn)" : C[k].color}"></b>${cur ? `<u style="left:${(frac * 100) / 1.2}%" title="Where you'd be at an even pace"></u>` : ""}</div>
            <small><span class="money">${money(sp)}</span> of <span class="money">${money(lim)}</span> · ${avg && avg !== BUDGETS[k] ? `<button class="hint" data-act="b-avg" data-cat="${k}" data-v="${avg}">3-month avg ${money(avg)}: use it</button>` : `3-month avg ${money(avg)}`}${!cur && sp < lim ? ` · <button class="hint" data-act="b-roll" data-cat="${k}" data-v="${lim - sp}">Roll ${money(lim - sp)} into next month</button>` : ""}</small></div>
          <div class="stepper"><button data-act="b-dec" data-cat="${k}" aria-label="Less">−</button><input data-bud="${k}" value="${BUDGETS[k]}" inputmode="numeric" aria-label="${esc(C[k].name)} budget"><button data-act="b-inc" data-cat="${k}" aria-label="More">+</button></div></div>`; }).join("")}
    </section>` : `<div class="card empty"><b>No budgets yet</b><p>Start from what you usually spend: the app sets one for each category you spend on most, using your average so far.</p><button class="btn primary" data-act="b-fill">Create budgets from my spending</button></div>`}
    ${unb.length ? `<section class="card" style="margin-top:12px"><div class="ch"><h3>Spending without a budget this month</h3></div>
      ${unb.map(([k, v]) => `<div class="brow" style="grid-template-columns:minmax(0,1fr) auto auto"><span class="nm"><i style="background:${C[k].color}"></i>${esc(C[k].name)}${C[k].isNew ? ' <span class="new-tag" style="font-size:10.5px;font-weight:650;color:var(--accent);background:var(--accent-soft);padding:1px 6px;border-radius:99px">new</span>' : ""}</span><span class="money">${money(v)}</span><button class="btn small" data-act="set-budget" data-cat="${k}" data-v="${avg3(k, m) || Math.round(v / 10) * 10}">${icon("plus", 14)}Budget ${money(avg3(k, m) || Math.round(v / 10) * 10)}</button></div>`).join("")}</section>` : ""}`;
}

// ---------- Home ----------
function overview() {
  const m = TODAY.slice(0, 8) + "01", n = days(m, TODAY), now = sum(m, TODAY), lm = addMonths(m, -1), was = sum(lm, addDays(lm, n - 1)), review = TX.filter((t) => t.cat === "other").length;
  const over = Object.keys(BUDGETS).filter((k) => (now.cats[k] || 0) > BUDGETS[k]).length;
  return `<div class="head"><h1>Good evening, Maya</h1><button class="btn primary add" data-act="add">${icon("plus")}Add<span class="kbd" style="color:inherit;border-color:rgba(255,255,255,.5)">N</span></button></div>
    <div class="qa">
      <button data-act="add"><span class="qi">${icon("plus")}</span>Add a transaction<small>Cash, a split bill, anything the bank missed</small></button>
      <button data-act="go-review"><span class="qi ${review ? "w" : ""}">${icon("edit")}</span>Review ${review} transaction${review === 1 ? "" : "s"}<small>${review ? "The app couldn't tell what these were" : "All sorted"}</small></button>
      <button data-act="go-cmp"><span class="qi">${icon("compare")}</span>Compare months<small>December so far vs the same days of November</small></button>
      <button data-act="go-budget"><span class="qi">${icon("target")}</span>${Object.keys(BUDGETS).length ? `Budgets${over ? ` · ${over} over` : ""}` : "Set up budgets"}<small>${Object.keys(BUDGETS).length ? "Adjust amounts, roll over leftovers" : "Start from your averages in one tap"}</small></button>
    </div>
    <div class="cards"><section class="card"><div class="ch"><h3>This month so far</h3><button class="btn plain small" data-act="go-cmp">Open Spending</button></div>
      <p class="headline" style="margin:0 0 6px">${money(now.spent)} spent in ${n} days, ${delta(now.spent, was.spent)} vs Nov 1–${n}</p>
      ${Object.entries(now.cats).sort((a, b) => b[1] - a[1]).slice(0, 5).map(([k, v]) => `<div class="cat"><i style="background:${C[k].color}"></i><span>${esc(C[k].name)}</span><span class="money">${money(v)} ${delta(v, was.cats[k] || 0, { pctOnly: true })}</span></div>`).join("")}</section>
    <section class="card"><div class="ch"><h3>Recent</h3><button class="btn plain small" data-go="transactions">All</button></div>
      ${TX.slice(0, 6).map((t) => `<div class="trow" style="grid-template-columns:minmax(0,1fr) auto"><button class="tb" data-edit="${t.id}"><span>${esc(t.payee)}</span><small>${short(t.date)} · ${t.cat === "other" ? '<span style="color:var(--warn)">needs a category</span>' : esc(C[t.cat].name)}</small></button><span class="amt money ${t.amount > 0 ? "in" : ""}">${cents(t.amount)}</span></div>`).join("")}</section></div>`;
}
const accounts = () => `<div class="head"><h1>Accounts</h1></div><div class="card empty"><b>Not part of this mockup</b><p>Accounts are covered by the approved account-types mockup.</p></div>`;
const VIEWS = { overview, spending, transactions, budgets, accounts };

// ---------- sheets, jump picker, toasts ----------
let sheetOpts = {};
function sheet(html, opts = {}) {
  sheetOpts = opts; closeSheet(true);
  screen.insertAdjacentHTML("beforeend", `<div class="sheet-scrim" data-act="close"></div><div class="sheet" role="dialog" aria-modal="true"><button class="btn x" data-act="close" aria-label="Close">${icon("close", 16)}</button>${html}</div>`);
  $(".sheet input, .sheet button:not(.x)", screen)?.focus({ preventScroll: true });
}
function closeSheet(now) { $$(".sheet, .sheet-scrim", screen).forEach((e) => e.remove()); }
function jumpSheet() {
  const y0 = +minDate().slice(0, 4), y1 = +TODAY.slice(0, 4), years = []; for (let y = y1; y >= y0; y--) years.push(y);
  const pre = [["Last 7 days", addDays(TODAY, -6), TODAY], ["Last 30 days", addDays(TODAY, -29), TODAY], ["Last 90 days", addDays(TODAY, -89), TODAY], ["Year to date", TODAY.slice(0, 5) + "01-01", TODAY], ["Last 12 months", addDays(addMonths(TODAY.slice(0, 8) + "01", -11), 0), TODAY], ["Last year", `${y1 - 1}-01-01`, `${y1 - 1}-12-31`]];
  sheet(`<h2>Choose a period</h2>
    ${years.map((y) => `<div><div class="ch" style="margin:6px 0"><h3>${y}</h3><button class="btn plain small" data-jy="${y}">Whole year</button></div>
      <div class="quick">${MON.map((mn, i) => { const s = `${y}-${String(i + 1).padStart(2, "0")}-01`; return s > TODAY || endOfMonth(s) < minDate() ? "" : `<button data-jm="${s}" ${st.gran === "month" && period().from === s ? 'style="background:var(--accent);color:#fff;border-color:transparent"' : ""}>${mn}</button>`; }).join("")}</div></div>`).join("")}
    <div><h3 class="faint" style="margin:8px 0 6px">Custom range</h3><div class="quick">${pre.map(([n, f, t]) => `<button data-jc="${f}|${t}">${n}</button>`).join("")}</div></div>
    <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px"><label class="field">From<input type="date" id="j-from" value="${st.cfrom}" min="${minDate()}" max="${TODAY}"></label><label class="field">To<input type="date" id="j-to" value="${st.cto}" min="${minDate()}" max="${TODAY}"></label></div>
    <p class="field"><span class="msg" id="j-err"></span></p><button class="btn primary" data-act="j-apply">Show this range</button>`);
}
let toastTimer, undoFn = null;
function toast(msg, undo) {
  $(".toast", screen)?.remove(); undoFn = undo || null;
  screen.insertAdjacentHTML("beforeend", `<div class="toast" role="status">${icon("check", 16)}<span>${esc(msg)}</span>${undo ? `<button class="btn plain small" data-act="undo" style="color:inherit;text-decoration:underline">Undo</button>` : ""}</div>`);
  clearTimeout(toastTimer); toastTimer = setTimeout(() => $(".toast", screen)?.remove(), 5000);
}
const snapshot = () => { const tx = JSON.parse(JSON.stringify(TX)), b = { ...BUDGETS }, r = { ...ROLL }; return () => { TX = tx; BUDGETS = b; ROLL = r; st.sel.clear(); render(); }; };
const nameOf = (id) => C[id].name;

// ---------- events ----------
function go(view) { st.view = view; closeSheet(); render(); $("#main")?.scrollTo(0, 0); }
screen.addEventListener("click", (e) => {
  const el = e.target.closest("[data-resort],[data-act],[data-go],[data-gran],[data-sort],[data-cat],[data-edit],[data-pick],[data-dir],[data-jm],[data-jy],[data-jc],[data-month]");
  if (!el) return;
  const a = el.dataset;
  if (a.go) return go(a.go);
  if (a.gran) { st.gran = a.gran; if (a.gran === "custom") return jumpSheet(); if (st.cmp === "pick") st.cmpAnchor = shift(period(), -12).from; return render(); }
  if (a.sort) { st.sort = a.sort; return render(); }
  if (a.month) { st.gran = "month"; st.anchor = a.month; return render(); }
  if (a.jm) { st.gran = "month"; st.anchor = a.jm; closeSheet(); return render(); }
  if (a.jy) { st.gran = "year"; st.anchor = a.jy + "-01-01"; closeSheet(); return render(); }
  if (a.jc) { const [f, t] = a.jc.split("|"); st.gran = "custom"; st.cfrom = f < minDate() ? minDate() : f; st.cto = t; closeSheet(); return render(); }
  if (a.pick) { if (st.bulkPick) { const r = snapshot(), ids = [...st.sel]; for (const t of TX) if (st.sel.has(t.id)) { t.cat = a.pick; t.userSet = true; delete t.splits; } st.sel.clear(); st.bulkPick = false; closeSheet(); render(); return toast(`Moved ${ids.length} to ${nameOf(a.pick)}`, r); } readDraft(); draft.cat = a.pick; return renderEdit(sheetOpts.isNew); }
  if (a.dir) { readDraft(); draft.amount = Math.abs(draft.amount) * (a.dir === "in" ? 1 : -1); if (draft.splits) draft.splits.forEach((s) => (s.amount = Math.abs(s.amount) * (a.dir === "in" ? 1 : -1))); return renderEdit(sheetOpts.isNew); }
  if (a.edit) return editSheet(a.edit);
  if (a.resort) { resortMode = a.resort; return resortSheet(); }
  if (a.cat && !a.act) return catSheet(a.cat);
  const p = period();
  switch (a.act) {
    case "prev": case "next": { const n = a.act === "prev" ? -1 : 1; if (st.gran === "custom") { const q = shift(p, n); st.cfrom = q.from; st.cto = q.to > TODAY ? TODAY : q.to; } else st.anchor = addMonths(p.from, n * step[st.gran]); return render(); }
    case "jump": return jumpSheet();
    case "today": st.anchor = TODAY; if (st.gran === "custom") st.gran = "month"; return render();
    case "cprev": case "cnext": st.cmpAnchor = addMonths(st.cmpAnchor.slice(0, 8) + "01", (a.act === "cprev" ? -1 : 1) * (st.gran === "custom" ? 1 : step[st.gran])); return render();
    case "j-apply": { const f = $("#j-from").value, t = $("#j-to").value; if (!f || !t || f > t) { $("#j-err").textContent = "Pick a start date on or before the end date."; return; } st.gran = "custom"; st.cfrom = f; st.cto = t; closeSheet(); return render(); }
    case "close": return closeSheet();
    case "undo": undoFn && undoFn(); $(".toast", screen)?.remove(); return;
    case "add": return editSheet(null);
    case "resort": resortMode = "keep"; return resortSheet();
    case "resort-go": { const r = snapshot(), { changes } = resortMoves(resortMode); for (const [t, c] of changes) { t.cat = c; delete t.learned; if (resortMode === "fresh") t.userSet = false; } closeSheet(); render(); return toast(`${changes.length} transactions re-sorted`, r); }
    case "review": st.review = !st.review; return render();
    case "clear-f": st.fcat = st.facct = st.q = ""; st.review = false; return render();
    case "cat-tx": st.fcat = a.cat; st.review = false; st.q = ""; return go("transactions");
    case "go-review": st.review = true; st.fcat = ""; st.gran = "year"; st.anchor = TODAY; return go("transactions");
    case "go-cmp": st.gran = "month"; st.anchor = TODAY; st.cmp = "prev"; return go("spending");
    case "go-budget": return go("budgets");
    case "set-budget": { const r = snapshot(); BUDGETS[a.cat] = +a.v; closeSheet(); render(); return toast(`${nameOf(a.cat)} budget set to ${money(+a.v)} a month`, r); }
    case "bulk-clear": st.sel.clear(); return render();
    case "bulk-cat": st.bulkPick = true; return sheet(`<h2>Set category for ${st.sel.size}</h2>${catGrid("")}`);
    case "bulk-ex": { const r = snapshot(), n = st.sel.size; for (const t of TX) if (st.sel.has(t.id)) t.excluded = true; st.sel.clear(); render(); return toast(`${n} won't count as spending`, r); }
    case "bulk-del": { const r = snapshot(), n = st.sel.size; TX = TX.filter((t) => !st.sel.has(t.id)); st.sel.clear(); render(); return toast(`Deleted ${n}`, r); }
    case "split-on": readDraft(); draft.splits = [{ cat: draft.cat || "groceries", amount: draft.amount }, { cat: "shopping", amount: 0 }]; return renderEdit(sheetOpts.isNew);
    case "split-add": readDraft(); draft.splits.push({ cat: "other", amount: 0 }); return renderEdit(sheetOpts.isNew);
    case "split-rm": readDraft(); draft.splits.splice(+a.i, 1); if (draft.splits.length < 2) { draft.cat = draft.splits[0]?.cat || draft.cat; delete draft.splits; } return renderEdit(sheetOpts.isNew);
    case "split-off": readDraft(); draft.cat = draft.splits[0].cat; delete draft.splits; return renderEdit(sheetOpts.isNew);
    case "e-save": {
      readDraft();
      if (!draft.amount || !draft.payee) { toastErr(!draft.amount ? "#e-amt" : "#e-payee"); return; }
      if (!draft.splits && !draft.cat) { toast("Pick a category"); return; }
      if (draft.splits && Math.abs(draft.splits.reduce((x, s) => x + s.amount, 0) - draft.amount) > 0.005) { toast("Split lines need to add up to the amount"); return; }
      const r = snapshot(), isNew = !draft.id, rule = draft.vendorRule; delete draft.vendorRule;
      if (!isNew && TX.find((t) => t.id === draft.id).cat !== draft.cat) draft.userSet = true;
      if (isNew) { draft.id = "t" + ++seq; TX.unshift(draft); TX.sort((x, y) => (x.date < y.date ? 1 : -1)); } else TX[TX.findIndex((t) => t.id === draft.id)] = draft;
      let n = 0; if (rule) for (const t of TX) if (t.payee === draft.payee && !t.splits) { t.cat = draft.cat; t.userSet = true; n++; }
      closeSheet(); render(); return toast(isNew ? `Added ${draft.payee}` : rule ? `${n} from ${draft.payee} moved to ${nameOf(draft.cat)}` : "Saved", r);
    }
    case "e-del": { const r = snapshot(), nm = draft.payee; TX = TX.filter((t) => t.id !== draft.id); closeSheet(); render(); return toast(`Deleted ${nm}`, r); }
    case "bprev": st.budgetMonth = addMonths(st.budgetMonth, -1); return render();
    case "bnext": st.budgetMonth = addMonths(st.budgetMonth, 1); return render();
    case "b-inc": case "b-dec": BUDGETS[a.cat] = Math.max(0, BUDGETS[a.cat] + (a.act === "b-inc" ? 10 : -10)); return render();
    case "b-avg": { const r = snapshot(); BUDGETS[a.cat] = +a.v; render(); return toast(`${nameOf(a.cat)} set to ${money(+a.v)}`, r); }
    case "b-roll": { const r = snapshot(); ROLL[a.cat] = (ROLL[a.cat] || 0) + +a.v; st.budgetMonth = addMonths(st.budgetMonth, 1); render(); return toast(`${money(+a.v)} rolled into ${MONTH[mi(st.budgetMonth)]}`, r); }
    case "b-fill": { const r = snapshot(), m = st.budgetMonth; const top = SPEND_CATS.filter((c) => !["housing", "other", "taxes", "legal", "government", "debt", "childcare", "insurance"].includes(c.id)).map((c) => [c.id, avg3(c.id, m)]).filter(([, v]) => v >= 30); for (const [k, v] of top) BUDGETS[k] = v; render(); return toast(`${top.length} budgets set from your averages`, r); }
  }
});
function toastErr(sel) { const i = $(sel); i?.closest(".field")?.classList.add("err"); i?.focus(); }
screen.addEventListener("change", (e) => {
  const el = e.target;
  if (el.id === "cmp") { st.cmp = el.value; if (el.value === "pick") st.cmpAnchor = shift(period(), -12).from; return render(); }
  if (el.id === "fcat") { st.fcat = el.value; return render(); }
  if (el.id === "facct") { st.facct = el.value; return render(); }
  if (el.dataset.sel) { st.sel.has(el.dataset.sel) ? st.sel.delete(el.dataset.sel) : st.sel.add(el.dataset.sel); return render(); }
  if (el.dataset.bud) { BUDGETS[el.dataset.bud] = Math.max(0, parseInt(el.value.replace(/\D/g, "")) || 0); return render(); }
  if (el.dataset.samt != null || el.dataset.scat != null) { readDraft(); return renderEdit(sheetOpts.isNew); }
  if (el.id === "e-amt" && draft?.splits) { readDraft(); return renderEdit(sheetOpts.isNew); }
});
let qTimer;
screen.addEventListener("input", (e) => { if (e.target.id === "q") { clearTimeout(qTimer); qTimer = setTimeout(() => { st.q = e.target.value; render(); const i = $("#q"); i.focus(); i.setSelectionRange(i.value.length, i.value.length); }, 200); } });
screen.addEventListener("keydown", (e) => { if (e.key === "Enter" && e.target.matches("tr.cr")) catSheet(e.target.dataset.cat); });
document.addEventListener("keydown", (e) => {
  const typing = e.target.matches("input, select, textarea");
  if (e.key === "Escape") { closeSheet(); st.bulkPick = false; return; }
  if (typing || $(".sheet", screen)) return;
  if (e.key === "n" || e.key === "N") { e.preventDefault(); editSheet(null); }
  else if (e.key === "/" && st.view === "transactions") { e.preventDefault(); $("#q")?.focus(); }
  else if ((e.key === "ArrowLeft" || e.key === "ArrowRight") && (st.view === "spending" || st.view === "transactions")) { $(`[data-act="${e.key === "ArrowLeft" ? "prev" : "next"}"]:not(:disabled)`, screen)?.click(); }
});
// Chart tooltips
screen.addEventListener("pointermove", (e) => {
  const h = e.target.closest?.(".hit"), fig = $("#fig"); $(".tip", fig || screen)?.remove();
  if (!h || !fig) return; const r = fig.getBoundingClientRect();
  fig.insertAdjacentHTML("beforeend", `<div class="tip" style="left:${e.clientX - r.left}px;top:${e.clientY - r.top}px">${esc(h.dataset.tip)} · click to open</div>`);
});
screen.addEventListener("click", (e) => { const g = e.target.closest?.("g[data-month]"); if (g) { st.gran = "month"; st.anchor = g.dataset.month; render(); } });

// ---------- mockup toolbar ----------
function seg(id, attr, cb) { $$(`#${id} button`).forEach((b) => b.addEventListener("click", () => { $$(`#${id} button`).forEach((x) => x.setAttribute("aria-pressed", x === b)); cb(b.dataset[attr]); })); }
seg("data-seg", "data", (v) => { st.data = v; if (v !== "loading") { makeData(v); st.sel.clear(); if (v === "new" && st.anchor < "2026-10-01") st.anchor = TODAY; } render(); if (v === "loading") setTimeout(() => { st.data = "full"; $$("#data-seg button").forEach((x) => x.setAttribute("aria-pressed", x.dataset.data === "full")); render(); }, 1600); });
seg("device-seg", "device", (v) => { device.dataset.device = v; store.set("device", v); setTimeout(render, 450); });
seg("scheme-seg", "scheme", (v) => { device.dataset.scheme = v; store.set("scheme", v); });
$("#restart").addEventListener("click", () => { try { Object.keys(localStorage).filter((k) => k.startsWith("fbpr.")).forEach((k) => localStorage.removeItem(k)); } catch {} location.reload(); });
for (const [id, k] of [["device-seg", "device"], ["scheme-seg", "scheme"]]) { const v = store.get(k, null); if (v) $(`#${id} [data-${k}="${v}"]`)?.click(); }
if (st.data === "loading") st.data = "full";
$$("#data-seg button").forEach((x) => x.setAttribute("aria-pressed", x.dataset.data === st.data));
makeData(st.data);
render();
let lastW = 0; const roDevice = new ResizeObserver(() => { const w = device.clientWidth; if (Math.abs(w - lastW) > 40) { lastW = w; render(); } }); roDevice.observe(device);
}
