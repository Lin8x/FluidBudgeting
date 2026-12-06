// Mockup only: simulates account types, the net worth breakdown by type and the advice built on it.
// Everything here is made up. Nothing calls the real app, and nothing here ships.
{
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const screen = $("#screen"), device = $("#device");
const store = { get(k, d) { try { return localStorage.getItem("fbat." + k) ?? d; } catch { return d; } }, set(k, v) { try { localStorage.setItem("fbat." + k, v); } catch {} } };

// ---------- icons (paths from web/src/components/Icon.svelte) ----------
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
const money = (n, dp = 0) => (n < 0 ? "−" : "") + "$" + Math.abs(Math.round(n * 10 ** dp) / 10 ** dp).toLocaleString("en-US", { minimumFractionDigits: dp, maximumFractionDigits: dp });
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const frame = (fn) => requestAnimationFrame(() => requestAnimationFrame(fn));
const pct = (a, b) => (b ? Math.round((a / b) * 100) : 0);

// ---------- the type list ----------
// [id, label, net worth group, tax treatment, access]
// groups: cash inv ret prop debt; tax: cash taxable pre free; access: now days ret hard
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
for (const id of ["checking", "savings", "hysa", "money_market", "cd", "cash"]) Object.assign(T[id], { tax: "cash", access: id === "cd" ? "days" : "now" });
for (const id of ["brokerage", "crypto", "custodial"]) Object.assign(T[id], { tax: "taxable", access: "days" });
for (const id of ["k401", "b403", "b457", "tsp", "solo_k401", "pension", "trad_ira", "rollover_ira", "sep_ira", "simple_ira"]) Object.assign(T[id], { tax: "pre", access: "ret" });
for (const id of ["roth_k401", "roth_ira", "hsa", "plan529"]) Object.assign(T[id], { tax: "free", access: "ret" });
T.plan529.group = "inv"; T.plan529.access = "days";
for (const id of ["home", "vehicle", "other_asset"]) Object.assign(T[id], { tax: "none", access: "hard" });
for (const [, , list] of SECTIONS.slice(-1)) for (const [id] of list) Object.assign(T[id], { tax: "debt", access: "debt" });
const WORKPLACE = ["k401", "roth_k401", "b403", "b457", "tsp", "solo_k401"], IRA = ["trad_ira", "roth_ira"];
const LIMIT = { work: 24500, ira: 7500, hsa: 4400, simple: 17000 }, LIMIT27 = { work: 25500, ira: 7500, hsa: 4500, simple: 17500 };
const DEFAULT_APR = { credit_card: 22, student_loan: 6, auto_loan: 7, mortgage: 6.5, heloc: 8.5, personal_loan: 12, loc: 10, bnpl: 0, medical: 0, other_debt: 8 };
const TOP_APY = 4.0;

const GROUPS = { cash: ["Cash", "--g-cash"], inv: ["Investments", "--g-inv"], ret: ["Retirement and health", "--g-ret"], prop: ["Property", "--g-prop"], debt: ["Debts", "--g-debt"], none: ["Not sorted yet", "--g-none"] };
const LENSES = {
  type: { label: "Type", keys: ["cash", "inv", "ret", "prop", "none"], key: (a) => (a.type ? T[a.type].group : "none"), names: { cash: "Cash", inv: "Investments", ret: "Retirement and health", prop: "Property", none: "Not sorted yet" }, colors: { cash: "--g-cash", inv: "--g-inv", ret: "--g-ret", prop: "--g-prop", none: "--g-none" } },
  tax: { label: "Tax", keys: ["cash", "taxable", "pre", "free", "none", "unk"], key: (a) => (a.type ? T[a.type].tax : "unk"), names: { cash: "Cash (interest taxed yearly)", taxable: "Taxable investments", pre: "Pre-tax (taxed when you take it out)", free: "Tax-free (Roth, HSA, 529)", none: "Property", unk: "Not sorted yet" }, colors: { cash: "--x-cash", taxable: "--x-taxable", pre: "--x-pre", free: "--x-free", none: "--g-prop", unk: "--g-none" } },
  access: { label: "Access", keys: ["now", "days", "ret", "hard", "unk"], key: (a) => (a.type ? T[a.type].access : "unk"), names: { now: "Spendable today", days: "In a few days (sell first)", ret: "Mostly after 59½", hard: "Hard to sell", unk: "Not sorted yet" }, colors: { now: "--a-now", days: "--a-days", ret: "--a-ret", hard: "--a-hard", unk: "--g-none" } },
};

// ---------- made-up person and accounts ----------
const ME = { name: "Maya", age: 32, salary: 96000, essentials: 3100, spending: 3900, months: 4, why: "one income, no dependents" };
const BASE = () => [
  { id: "chk", name: "Everyday Checking", inst: "Harbor Bank", type: "checking", bal: 6840, apy: 0.01, purpose: "spending", sync: true },
  { id: "sav", name: "Savings", inst: "Harbor Bank", type: "savings", bal: 9200, apy: 0.01, purpose: "general", sync: true },
  { id: "rainy", name: "Rainy Day", inst: "Kestrel Online Bank", type: "hysa", bal: 12500, apy: 4.0, purpose: "emergency", sync: true, guess: ["hysa", "the bank pays 4.00%"], raw: "SAVINGS ••4410" },
  { id: "trip", name: "Japan trip", inst: "Kestrel Online Bank", type: "hysa", bal: 2300, apy: 4.0, purpose: "goal", sync: true },
  { id: "brk", name: "Brokerage", inst: "Summit Invest", type: "brokerage", bal: 21390, sync: true },
  { id: "btc", name: "Crypto", inst: "Coinyard", type: "crypto", bal: 1850, sync: true },
  { id: "k", name: "Work 401(k)", inst: "Northgate Retirement", type: "k401", bal: 79580, ytd: 18000, contribPct: 19, matchPct: 4, sync: true },
  { id: "roth", name: "Roth IRA", inst: "Summit Invest", type: "roth_ira", bal: 14200, ytd: 4000, sync: true, guess: ["roth_ira", "the name says Roth"], raw: "INDIV ROTH ••7731" },
  { id: "hsa", name: "HSA", inst: "Lumen Health Bank", type: "hsa", bal: 3900, ytd: 2600, invested: false, sync: true, guess: ["hsa", "the name says HSA"], raw: "HSA CASH ••0912" },
  { id: "car", name: "Car", inst: "", type: "vehicle", bal: 18998 },
  { id: "card", name: "Rewards Card", inst: "Harbor Bank", type: "credit_card", bal: -1865, apr: 24.99, limit: 7500, sync: true },
  { id: "stu", name: "Student loan", inst: "Federal loan servicer", type: "student_loan", bal: -18400, apr: 5.5, sync: true },
  { id: "auto", name: "Car loan", inst: "Harbor Bank", type: "auto_loan", bal: -11200, apr: 6.9, sync: true },
];
function dataset(kind) {
  if (kind === "empty") return [];
  const a = BASE();
  if (kind === "untyped") for (const x of a) if (x.guess) { x.type = ""; x.name = x.raw; x.purpose = ""; }
  return a;
}

// ---------- state ----------
const S = {
  data: store.get("data", "typed"), view: store.get("view", "wealth"), tab: store.get("tab", "accounts"),
  lens: store.get("lens", "type"), afterTax: false, taxRate: 22, accounts: [], undo: null, sheet: null, picker: false, asked: null,
};
S.accounts = dataset(S.data);

// ---------- calculations ----------
const isDebt = (a) => a.type && T[a.type].group === "debt";
function calc() {
  const live = S.accounts;
  const adj = (a) => (S.afterTax && a.type && T[a.type].tax === "pre" ? a.bal * (1 - S.taxRate / 100) : a.bal);
  const assets = live.filter((a) => !isDebt(a));
  const debts = live.filter(isDebt);
  const assetTotal = assets.reduce((s, a) => s + adj(a), 0);
  const debtTotal = debts.reduce((s, a) => s + a.bal, 0);
  const L = LENSES[S.lens];
  const by = {};
  for (const k of L.keys) by[k] = { total: 0, list: [] };
  for (const a of assets) { const k = L.key(a); by[k].total += adj(a); by[k].list.push(a); }
  const taxCut = S.afterTax ? assets.filter((a) => a.type && T[a.type].tax === "pre").reduce((s, a) => s + a.bal * (S.taxRate / 100), 0) : 0;
  return { assets, debts, assetTotal, debtTotal, net: assetTotal + debtTotal, by, adj, taxCut };
}
const sumType = (pred) => S.accounts.filter((a) => a.type && pred(a)).reduce((s, a) => s + a.bal, 0);
const cashTypes = ["checking", "savings", "hysa", "money_market", "cd", "cash"];

function emergency() {
  const tagged = S.accounts.filter((a) => a.purpose === "emergency" && cashTypes.includes(a.type));
  const held = tagged.reduce((s, a) => s + a.bal, 0);
  const target = ME.essentials * ME.months;
  return { tagged, held, target, months: held / ME.essentials };
}

// Advice: each item says why, what it's worth, and what to do. Ranked by urgency then dollars.
function advice() {
  const out = [], good = [];
  const acc = S.accounts;
  if (!acc.length) return { out, good };
  const untyped = acc.filter((a) => !a.type);
  if (untyped.length) out.push({ id: "untyped", tier: 0, cls: "warn", ic: "warn", title: `${untyped.length} synced account${untyped.length > 1 ? "s need" : " needs"} a type`, body: `Until you confirm what ${untyped.length > 1 ? "they are" : "it is"}, ${money(untyped.reduce((s, a) => s + a.bal, 0))} counts toward net worth but not toward your emergency fund, retirement or tax mix, so the advice below is incomplete.`, act: ["Review", "review"] });

  const em = emergency();
  const checking = acc.filter((a) => a.type === "checking");
  const buffer = ME.spending; // keep about a month of spending in checking
  const goalCash = acc.filter((a) => a.purpose === "goal").reduce((s, a) => s + a.bal, 0);
  const cashAll = sumType((a) => cashTypes.includes(a.type));
  const spare = Math.max(0, cashAll - Math.max(em.held, em.target) - buffer - goalCash);

  if (!em.tagged.length) {
    out.push({ id: "tag-em", tier: 1, cls: "warn", ic: "shield", title: "Which account is your emergency fund?", body: `Tag a savings account as your emergency fund so it's measured on its own. You'd want ${money(em.target)}: ${ME.months} months of essentials (${ME.why}).`, act: ["Pick one", "tag-em"] });
  } else if (em.held < em.target) {
    out.push({ id: "em", tier: 1, cls: "warn", ic: "shield", title: `Emergency fund covers ${em.months.toFixed(1)} of ${ME.months} months`, body: `${money(em.target - em.held)} to go. ${spare > 0 ? `You have ${money(spare)} of other cash you could move in.` : "Point part of each paycheck at it until it's full."}`, meter: pct(em.held, em.target), act: spare > 0 ? ["Try it", "fill-em"] : null });
  } else {
    good.push({ title: `Emergency fund covers ${em.months.toFixed(1)} months`, body: `${em.tagged.map((a) => a.name).join(" and ")} hold${em.tagged.length > 1 ? "" : "s"} ${money(em.held)}, above your ${ME.months}-month target of ${money(em.target)}.` });
    const slow = em.tagged.filter((a) => (a.apy ?? 0) < 2);
    if (slow.length) out.push({ id: "em-apy", tier: 2, ic: "trend", title: `Your emergency fund earns ${slow[0].apy}%`, body: `High-yield savings accounts pay about ${TOP_APY}% and are just as safe and reachable.`, gain: slow.reduce((s, a) => s + (a.bal * (TOP_APY - (a.apy ?? 0))) / 100, 0) });
  }

  for (const c of acc.filter((a) => a.type === "credit_card" && a.bal < 0 && (a.apr || 22) >= 15)) {
    const apr = c.apr || DEFAULT_APR.credit_card, cost = (-c.bal * apr) / 100;
    out.push({ id: "card:" + c.id, tier: 0, cls: "warn", ic: "card", title: `Pay off ${c.name} (${apr}% APR)`, body: spare >= -c.bal ? `Its ${money(-c.bal)} balance costs about ${money(cost)} a year if carried. You have ${money(spare)} of cash beyond your emergency fund, goals and a month in checking, so you can clear it today.` : `Its ${money(-c.bal)} balance costs about ${money(cost)} a year if carried. Pay more than the minimum each month, before investing outside your 401(k) match.`, gain: cost, act: spare >= -c.bal ? ["Try it", "pay:" + c.id] : null });
  }

  for (const a of acc.filter((x) => ["savings", "money_market"].includes(x.type) && x.purpose !== "emergency" && (x.apy ?? 0) < 2 && x.bal > 1000)) {
    out.push({ id: "drag:" + a.id, tier: 2, ic: "trend", title: `Move ${a.name} to high-yield savings`, body: `${money(a.bal)} earns ${a.apy ?? 0}% (about ${money((a.bal * (a.apy ?? 0)) / 100)} a year). At ${TOP_APY}% it would earn about ${money((a.bal * TOP_APY) / 100)}.`, gain: (a.bal * (TOP_APY - (a.apy ?? 0))) / 100, act: ["Try it", "drag:" + a.id] });
  }
  for (const c of checking) {
    const extra = c.bal - buffer * 1.5;
    if (extra > 1000) out.push({ id: "chk:" + c.id, tier: 2, ic: "trend", title: `${c.name} holds ${money(c.bal - buffer)} more than a month of spending`, body: `About ${money(buffer)} covers a month. Moving ${money(c.bal - buffer)} to high-yield savings earns about ${money(((c.bal - buffer) * TOP_APY) / 100)} a year.`, gain: ((c.bal - buffer) * (TOP_APY - (c.apy ?? 0))) / 100, act: ["Try it", "chk:" + c.id] });
  }

  const work = acc.filter((a) => WORKPLACE.includes(a.type));
  if (work.length) {
    const k = work[0];
    if ((k.matchPct ?? 0) > (k.contribPct ?? 0)) out.push({ id: "match", tier: 0, cls: "warn", ic: "piggy", title: `Get your full employer match`, body: `You put in ${k.contribPct}% and your employer matches up to ${k.matchPct}%. Raising to ${k.matchPct}% is free money.`, gain: (ME.salary * (k.matchPct - k.contribPct)) / 100 });
    else if (k.matchPct) good.push({ title: "Full employer match", body: `You put in ${k.contribPct}%, above the ${k.matchPct}% your employer matches.` });
    const ytd = work.reduce((s, a) => s + (a.ytd ?? 0), 0), room = LIMIT.work - ytd;
    const pre = work.some((a) => T[a.type].tax === "pre");
    if (room > 0) out.push({ id: "k-room", tier: 3, ic: "clock", when: "By Dec 31 · 25 days left", title: `${money(room)} of 2026 401(k) room left`, body: `You've put in ${money(ytd)} of the ${money(LIMIT.work)} limit. ${pre ? `Raising your last December paychecks would cut this year's taxes by about ${money(room * S.taxRate / 100)} (at ${S.taxRate}%).` : "Roth money grows tax-free."} The 2027 limit is ${money(LIMIT27.work)}.`, gain: pre ? (room * S.taxRate) / 100 : 0, gainNote: "less tax this year", meter: pct(ytd, LIMIT.work), act: ["Try it", "k-room"] });
    else good.push({ title: "401(k) maxed for 2026", body: `${money(ytd)} in. Next year's limit is ${money(LIMIT27.work)}.` });
  } else if (acc.length > 3) {
    out.push({ id: "no-work", tier: 3, ic: "piggy", title: "No workplace retirement account yet", body: "If your job offers a 401(k) or 403(b), add it here so contributions and any match are tracked." });
  }

  const iras = acc.filter((a) => IRA.includes(a.type));
  const iraYtd = iras.reduce((s, a) => s + (a.ytd ?? 0), 0), iraRoom = LIMIT.ira - iraYtd;
  if (iras.length && iraRoom > 0) out.push({ id: "ira", tier: 3, ic: "clock", when: "By Apr 15, 2027", title: `${money(iraRoom)} of 2026 IRA room left`, body: `You've put ${money(iraYtd)} into ${iras.map((a) => a.name).join(" and ")} for 2026. Your income is under the Roth limit ($153,000 single), so it can all go to the Roth. ${spare >= iraRoom ? `Your spare cash covers it.` : ""}`, meter: pct(iraYtd, LIMIT.ira), act: spare >= iraRoom ? ["Try it", "ira"] : null });
  else if (!iras.length && spare > 2000) out.push({ id: "open-ira", tier: 3, ic: "piggy", title: "Open a Roth IRA", body: `You have ${money(spare)} of spare cash and no IRA. A Roth IRA takes up to ${money(LIMIT.ira)} a year, and it grows tax-free.` });

  const hsa = acc.find((a) => a.type === "hsa");
  if (hsa) {
    const room = LIMIT.hsa - (hsa.ytd ?? 0);
    if (!hsa.invested && hsa.bal > 2000) out.push({ id: "hsa-inv", tier: 2, ic: "heart", title: `Invest your HSA beyond ${money(2000)}`, body: `${money(hsa.bal)} sits in HSA cash. Keeping about a deductible in cash and investing the rest lets it grow tax-free for medical costs later. At 7% a year (an assumption) that's about ${money((hsa.bal - 2000) * 0.07)} a year.`, gain: (hsa.bal - 2000) * 0.07, gainNote: "expected, not certain", act: ["Try it", "hsa-inv"] });
    if (room > 0) out.push({ id: "hsa-room", tier: 3, ic: "clock", when: "By Apr 15, 2027", title: `${money(room)} of 2026 HSA room left`, body: `The self-only limit is ${money(LIMIT.hsa)} and you've put in ${money(hsa.ytd ?? 0)}. HSA money goes in pre-tax and comes out tax-free for medical costs.`, meter: pct(hsa.ytd ?? 0, LIMIT.hsa) });
  }

  const pre = sumType((a) => T[a.type].tax === "pre" && T[a.type].group === "ret"), free = sumType((a) => T[a.type].tax === "free" && T[a.type].group === "ret");
  if (pre + free > 0) {
    const share = pct(pre, pre + free);
    if (share > 75) out.push({ id: "mix", tier: 4, ic: "scale", title: `${share}% of your retirement money is pre-tax`, body: `That money is taxed when you take it out. At ${ME.age}, sending part of new 401(k) money to Roth (if your plan offers it) spreads your tax risk.` });
    else good.push({ title: "Balanced tax mix", body: `${share}% pre-tax and ${100 - share}% tax-free across retirement accounts.` });
  }

  const em2 = emergency();
  if (spare > 3000 && em2.held >= em2.target && !acc.some((a) => a.type === "credit_card" && a.bal < -0)) out.push({ id: "spare", tier: 3, ic: "trend", title: `${money(spare)} of cash beyond what you need`, body: `Your emergency fund is full, your goals are set aside and checking has a month. Fill your IRA room first, then consider your brokerage account.` });

  for (const d of acc.filter((a) => ["auto_loan", "student_loan", "personal_loan"].includes(a.type) && a.bal < 0)) {
    const apr = d.apr || DEFAULT_APR[d.type];
    if (apr > TOP_APY + 1) out.push({ id: "debt:" + d.id, tier: 4, ic: "info", title: `Extra payments on ${d.name} earn ${apr}%`, body: `That beats high-yield savings (about ${TOP_APY}%), with no risk. Worth it once the emergency fund is full and the card is clear.` });
  }
  const cards = acc.filter((a) => a.type === "credit_card" && a.limit);
  if (cards.length) { const u = pct(-cards.reduce((s, a) => s + Math.min(0, a.bal), 0), cards.reduce((s, a) => s + a.limit, 0)); if (u <= 30) good.push({ title: `Card use at ${u}%`, body: "Under 30% of your limits, the usual advice." }); }

  out.sort((a, b) => a.tier - b.tier || (b.gain ?? 0) - (a.gain ?? 0));
  return { out, good };
}

// ---------- actions that change the data (with Undo) ----------
const find = (id) => S.accounts.find((a) => a.id === id);
const snap = () => JSON.stringify(S.accounts);
function apply(label, fn) { const before = snap(); fn(); S.undo = before; render(); toast(label, true); }
function bestHysa() { return S.accounts.filter((a) => a.type === "hysa").sort((a, b) => (b.purpose === "emergency") - (a.purpose === "emergency"))[0]; }
function moveTo(from, to, amt) { from.bal -= amt; to.bal += amt; }
function sources() { const em = emergency(); return S.accounts.filter((a) => ["savings", "money_market", "checking"].includes(a.type) && a.purpose !== "emergency" && a.purpose !== "goal").map((a) => ({ a, free: a.type === "checking" ? a.bal - ME.spending : a.bal })).filter((x) => x.free > 0).sort((x, y) => y.free - x.free); }
function takeCash(amt, to) { let left = amt; for (const { a, free } of sources()) { const t = Math.min(free, left); a.bal -= t; left -= t; if (left <= 0) break; } if (to) to.bal += amt - left; return amt - left; }
const DO = {
  review: () => openSheet({ kind: "review" }),
  "tag-em": () => openSheet({ kind: "tag-em" }),
  "fill-em": () => { const em = emergency(); apply("Moved cash into your emergency fund", () => takeCash(em.target - em.held, em.tagged[0])); },
  "k-room": () => { const k = S.accounts.find((a) => WORKPLACE.includes(a.type)); const room = LIMIT.work - (k.ytd ?? 0); apply(`Simulated ${money(room)} more from December paychecks`, () => { k.ytd = (k.ytd ?? 0) + room; k.bal += room; const c = find("chk") || S.accounts.find((a) => a.type === "checking"); if (c) c.bal -= Math.round(room * (1 - S.taxRate / 100)); }); },
  ira: () => { const r = S.accounts.find((a) => a.type === "roth_ira") || S.accounts.find((a) => IRA.includes(a.type)); const room = LIMIT.ira - S.accounts.filter((a) => IRA.includes(a.type)).reduce((s, a) => s + (a.ytd ?? 0), 0); apply(`Moved ${money(room)} into ${r.name}`, () => { takeCash(room, r); r.ytd = (r.ytd ?? 0) + room; }); },
  "hsa-inv": () => apply("HSA set to invested", () => { S.accounts.find((a) => a.type === "hsa").invested = true; }),
};
function act(key) {
  if (DO[key]) return DO[key]();
  const [k, id] = key.split(":"), a = find(id);
  if (k === "pay") return apply(`Paid off ${a.name}`, () => takeCash(-a.bal, a));
  if (k === "drag") { const h = bestHysa(); if (h) return apply(`Moved ${money(a.bal)} to ${h.name}`, () => moveTo(a, h, a.bal)); return apply(`${a.name} changed to high-yield savings`, () => { a.type = "hysa"; a.apy = TOP_APY; }); }
  if (k === "chk") { const h = bestHysa(); const amt = a.bal - ME.spending; if (h) return apply(`Moved ${money(amt)} to ${h.name}`, () => moveTo(a, h, amt)); }
}

// ---------- rendering ----------
const NAV = [["home", "overview", "Home"], ["activity", "transactions", "Activity"], ["plan", "target", "Plan"], ["wealth", "bank", "Wealth"], ["insights", "sparkle", "Insights"]];
function shell(inner) {
  const nav = NAV.map(([id, ic, t]) => `<button class="nav" data-go="${id}" ${S.view === id ? 'aria-current="page"' : ""}>${icon(ic)}${t}</button>`).join("");
  return `<div class="app"><nav class="side" aria-label="Sections"><span class="brand"><svg width="20" height="20" viewBox="0 0 40 40" aria-hidden="true"><rect width="40" height="40" rx="10" fill="#1769e0"/><rect x="11" y="16" width="5" height="12" rx="2" fill="#fff"/><rect x="18" y="12" width="5" height="16" rx="2" fill="#fff"/><rect x="25" y="8" width="5" height="20" rx="2" fill="#fff"/><path d="M4 30c6-4 12 2 18-1s10-4 14-2v13H4z" fill="#2ed3a0"/></svg>FluidBudgeting</span>
    <span class="nav-pill" id="nav-pill"></span>${nav}<button class="nav" data-go="settings">${icon("settings")}Settings</button></nav>
    <main class="main" id="main"><div class="in">${inner}</div></main>
    <nav class="tabbar" aria-label="Sections">${NAV.map(([id, ic, t]) => `<button data-go="${id}" ${S.view === id ? 'aria-current="page"' : ""}>${icon(ic, 22)}${t}</button>`).join("")}</nav></div>`;
}
function bar(c, thin = false) {
  const L = LENSES[S.lens];
  const parts = L.keys.filter((k) => c.by[k].total > 0);
  return `<div class="stack-bar${thin ? " thin" : ""}" role="img" aria-label="${esc(parts.map((k) => `${L.names[k]} ${money(c.by[k].total)}`).join(", "))}">${parts.map((k) => `<i data-w="${(c.by[k].total / c.assetTotal) * 100}" data-k="${k}" title="${esc(L.names[k])}: ${money(c.by[k].total)}" style="background:var(${L.colors[k]})"></i>`).join("")}</div>`;
}
function legend(c, withPct = true) {
  const L = LENSES[S.lens];
  return `<div class="legend">${L.keys.filter((k) => c.by[k].total > 0).map((k) => `<span data-k="${k}"><i style="background:var(${L.colors[k]})"></i>${esc(L.names[k])} <b class="money">${money(c.by[k].total)}</b>${withPct ? `<span class="pct">${pct(c.by[k].total, c.assetTotal)}%</span>` : ""}</span>`).join("")}</div>`;
}
const lensSeg = () => `<div class="seg lens" role="group" aria-label="Split by">${Object.entries(LENSES).map(([k, L]) => `<button data-lens="${k}" aria-pressed="${S.lens === k}">${L.label}</button>`).join("")}</div>`;
function typeChip(a) {
  if (!a.type) return `<span class="tchip need">${icon("warn", 11)}Needs a type</span>`;
  const g = GROUPS[T[a.type].group];
  return `<span class="tchip"><i style="background:var(${g[1]})"></i>${T[a.type].label}</span>${a.purpose === "emergency" ? `<span class="tchip em">${icon("shield", 11)}Emergency fund</span>` : a.purpose === "goal" ? `<span class="tchip">${icon("target", 11)}Goal</span>` : ""}`;
}
function detail(a) {
  const bits = [];
  if (a.inst) bits.push(esc(a.inst));
  if (a.sync) bits.push("synced");
  if (a.type && cashTypes.includes(a.type) && a.apy != null) bits.push(`${a.apy}% APY`);
  if (WORKPLACE.includes(a.type)) bits.push(`${money(a.ytd ?? 0)} of ${money(LIMIT.work)} in for 2026`);
  if (IRA.includes(a.type)) bits.push(`${money(a.ytd ?? 0)} of ${money(LIMIT.ira)} in for 2026`);
  if (a.type === "hsa") bits.push(`${money(a.ytd ?? 0)} of ${money(LIMIT.hsa)} in for 2026 · ${a.invested ? "invested" : "all in cash"}`);
  if (isDebt(a) && a.apr) bits.push(`${a.apr}% APR`);
  if (a.type === "credit_card" && a.limit) bits.push(`${pct(-a.bal, a.limit)}% of ${money(a.limit)} used`);
  if (!a.type && a.guess) bits.push(`Looks like ${T[a.guess[0]].label}`);
  return bits.join(" · ");
}
function accountsView(c) {
  const un = S.accounts.filter((a) => !a.type);
  const order = ["cash", "inv", "ret", "prop", "debt", "none"];
  const grouped = order.map((g) => [g, S.accounts.filter((a) => (a.type ? T[a.type].group : "none") === g)]).filter(([, l]) => l.length);
  return `${un.length ? `<div class="notice">${icon("warn")}<span><b>${un.length} synced accounts need a type.</b> We guessed from their names. Confirm so net worth and advice can use them.</span><button class="btn small" data-act="review">Review</button></div>` : ""}
  <div class="card">
    ${grouped.map(([g, list]) => `<section class="grp" aria-label="${GROUPS[g][0]}"><div class="grp-h"><i class="dot" style="background:var(${GROUPS[g][1]})"></i>${GROUPS[g][0]}<span class="money">${money(list.reduce((s, a) => s + a.bal, 0))}</span></div>
      ${list.map((a) => `<button class="row-a" data-edit="${a.id}" id="row-${a.id}"><span class="nm">${esc(a.name)} ${typeChip(a)}</span><b class="money">${money(a.bal)}</b><small>${detail(a)}</small></button>`).join("")}</section>`).join("")}
  </div>`;
}
function limitsCard() {
  const work = S.accounts.filter((a) => WORKPLACE.includes(a.type)), iras = S.accounts.filter((a) => IRA.includes(a.type)), hsa = S.accounts.find((a) => a.type === "hsa");
  const rows = [];
  if (work.length) rows.push(["401(k) and similar", work.reduce((s, a) => s + (a.ytd ?? 0), 0), LIMIT.work, "Dec 31"]);
  if (iras.length) rows.push(["IRAs (traditional + Roth)", iras.reduce((s, a) => s + (a.ytd ?? 0), 0), LIMIT.ira, "Apr 15, 2027"]);
  if (hsa) rows.push(["HSA (self-only)", hsa.ytd ?? 0, LIMIT.hsa, "Apr 15, 2027"]);
  if (!rows.length) return `<div class="card"><div class="ch"><h3>Retirement contributions for 2026</h3></div><p class="faint">Add a 401(k), IRA or HSA to track how much of this year's limit you've used.</p></div>`;
  return `<div class="card"><div class="ch"><h3>Retirement contributions for 2026</h3></div><div class="limits">${rows.map(([n, y, l, d]) => `<div class="lim"><div class="row"><span>${n}</span><span class="money"><b>${money(y)}</b> <span class="faint">of ${money(l)}</span></span></div><div class="meter"><i class="${y >= l ? "full" : ""}" data-w="${Math.min(100, pct(y, l))}" style="width:0"></i></div><span class="faint">${y >= l ? "Maxed" : `${money(l - y)} left · until ${d}`}</span></div>`).join("")}</div></div>`;
}
function networthView(c) {
  const L = LENSES[S.lens];
  const tableRows = L.keys.filter((k) => c.by[k].list.length).map((k) => `<tr class="grp-row"><td colspan="2" style="padding-top:12px"><span class="legend"><span><i style="background:var(${L.colors[k]})"></i><b>${esc(L.names[k])}</b></span></span></td><td class="money"><b>${money(c.by[k].total)}</b></td></tr>${c.by[k].list.map((a) => `<tr><td style="padding-left:16px">${esc(a.name)}</td><td class="faint">${a.type ? T[a.type].label : "Needs a type"}</td><td class="money">${money(c.adj(a))}</td></tr>`).join("")}`).join("");
  return `<div class="card hero-nw">
      <div class="top"><div><small class="muted">${S.afterTax ? "Net worth after tax (estimate)" : "Net worth"}</small><div class="big money" id="nw-big">${money(c.net)}</div></div>
        <div class="kpi"><small>Own</small><b class="money">${money(c.assetTotal)}</b></div><div class="kpi"><small>Owe</small><b class="money">${money(c.debtTotal)}</b></div>
        <span class="spacer"></span>${lensSeg()}</div>
      ${bar(c)}${legend(c)}
      ${c.debts.length ? `<div class="debt-line"><span>Debts</span><div class="stack-bar thin">${c.debts.map((d) => `<i data-w="${(-d.bal / c.assetTotal) * 100}" title="${esc(d.name)}: ${money(d.bal)}" style="background:var(--g-debt);opacity:${0.55 + 0.45 * (-d.bal / -c.debtTotal)}"></i>`).join("")}</div><b class="money">${money(c.debtTotal)}</b></div>` : ""}
      <div class="at"><label class="at-l"><input type="checkbox" class="switch" id="after-tax" ${S.afterTax ? "checked" : ""}> After tax</label><span class="faint">${S.afterTax ? `Pre-tax accounts count at ${100 - S.taxRate}%, about ${money(c.taxCut)} less.` : "Pre-tax accounts like a 401(k) owe income tax when you take money out."}</span>${S.afterTax ? `<label class="rate">Tax rate <input class="inp" id="tax-rate" type="number" min="0" max="50" value="${S.taxRate}">%</label>` : ""}</div>
    </div>
    <div class="two"><div class="card"><div class="ch"><h3>By ${L.label.toLowerCase()}</h3></div><table class="mini-t"><tbody>${tableRows}<tr class="tot"><td colspan="2">Debts</td><td class="money">${money(c.debtTotal)}</td></tr><tr class="tot"><td colspan="2">Net worth${S.afterTax ? " after tax" : ""}</td><td class="money">${money(c.net)}</td></tr></tbody></table></div>
    <div class="recs">${limitsCard()}<div class="card"><div class="ch"><h3>What the splits mean</h3></div><p class="faint"><b>Type</b> groups accounts by what they are. <b>Tax</b> shows what you'll owe when you use the money: pre-tax is taxed on the way out, Roth and HSA aren't. <b>Access</b> shows how fast you could spend it: retirement money mostly waits until 59½ without a penalty.</p></div></div></div>`;
}
function recCard(r) {
  return `<article class="card rec ${r.cls || ""}" id="rec-${r.id.replace(/[^a-z0-9-]/gi, "-")}"><span class="ri">${icon(r.ic)}</span><div>${r.when ? `<div class="when">${r.when}</div>` : ""}<h3>${esc(r.title)}</h3></div>
    ${r.gain ? `<div class="gain"><b class="money">+${money(r.gain)}</b><small>${r.gainNote || "a year"}</small></div>` : "<span></span>"}
    <p>${esc(r.body)}</p>${r.meter != null ? `<div class="meter"><i data-w="${Math.min(100, r.meter)}" style="width:0;background:var(--accent)"></i></div>` : ""}
    ${r.act ? `<div class="acts"><button class="btn small ${r.act[0] === "Try it" ? "" : "primary"}" data-act="${r.act[1]}">${r.act[0]}</button>${r.act[0] === "Try it" ? `<span class="faint">Shows the effect here. In the app you'd move the money yourself.</span>` : ""}</div>` : ""}</article>`;
}
function adviceView() {
  const { out, good } = advice();
  const tiers = [["Do first", [0, 1]], ["Earn more on what you have", [2]], ["Before the deadlines", [3]], ["Good to know", [4]]];
  const total = out.reduce((s, r) => s + (r.gainNote ? 0 : r.gain ?? 0), 0);
  return `<div class="card hero-nw"><div class="top"><div><small class="muted">From your account mix</small><div class="big money">+${money(total)}<span class="muted" style="font-size:15px;font-weight:500"> a year</span></div></div><p class="muted" style="max-width:52ch">That's what the money moves below would add in interest saved and earned, before the tax savings. Each suggestion says which accounts it looked at.</p></div></div>
    ${tiers.map(([t, ids]) => { const l = out.filter((r) => ids.includes(r.tier)); return l.length ? `<h2 class="sec-h">${t}</h2><div class="recs">${l.map(recCard).join("")}</div>` : ""; }).join("")}
    ${good.length ? `<h2 class="sec-h">Doing well</h2><div class="recs">${good.map((g) => `<article class="card rec good"><span class="ri">${icon("check")}</span><div><h3>${esc(g.title)}</h3></div><span></span><p>${esc(g.body)}</p></article>`).join("")}</div>` : ""}`;
}
function wealth(c) {
  const n = advice().out.filter((r) => r.tier <= 1).length;
  const tabs = [["accounts", "Accounts"], ["networth", "Net worth"], ["advice", "Advice"]];
  const empty = !S.accounts.length;
  const body = empty ? `<div class="card empty"><svg class="ill" viewBox="0 0 120 84" aria-hidden="true"><rect x="10" y="30" width="100" height="16" rx="8" fill="var(--track)"/><rect x="10" y="30" width="38" height="16" rx="8" fill="var(--g-cash)" opacity=".5"/><rect x="50" y="30" width="26" height="16" rx="0" fill="var(--g-ret)" opacity=".5"/><rect x="78" y="30" width="18" height="16" fill="var(--g-inv)" opacity=".5"/></svg><b>No accounts yet</b><p>Add your checking, savings, retirement and debts, and pick what each one is. Net worth then splits by type and the advice tab fills in.</p><div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:center"><button class="btn primary" data-act="add">${icon("plus", 16)}Add an account</button><button class="btn" data-act="connect">${icon("sync", 16)}Connect a bank</button></div></div>`
    : S.tab === "accounts" ? accountsView(c) : S.tab === "networth" ? networthView(c) : adviceView();
  return `<div class="head"><h1>Wealth</h1>${empty ? "" : `<button class="btn primary" data-act="add">${icon("plus", 16)}Add account</button>`}</div>
    <div class="sub-tabs" role="tablist">${tabs.map(([k, t]) => `<button role="tab" data-tab="${k}" ${S.tab === k ? 'aria-current="page" aria-selected="true"' : 'aria-selected="false"'}>${t}${k === "advice" && n && !empty ? `<span class="n">${n}</span>` : ""}</button>`).join("")}</div>${body}`;
}
const ASKS = [["How much more can I put in my Roth IRA?", () => { const y = S.accounts.filter((a) => IRA.includes(a.type)).reduce((s, a) => s + (a.ytd ?? 0), 0); return S.accounts.some((a) => a.type === "roth_ira") ? `For 2026 you've put in ${money(y)} of the ${money(LIMIT.ira)} IRA limit, so ${money(LIMIT.ira - y)} more, until April 15, 2027. Your income is under the Roth limit.` : "You don't have a Roth IRA yet. Add one and pick Roth IRA as its type."; }],
  ["Is my emergency fund big enough?", () => { const e = emergency(); return e.tagged.length ? `${e.tagged.map((a) => a.name).join(" and ")} hold ${money(e.held)}, which is ${e.months.toFixed(1)} months of essentials. Your target is ${ME.months} months (${money(e.target)}).` : "No account is tagged as your emergency fund yet. Open a savings account and set What it's for to Emergency fund."; }],
  ["How much of my net worth is in retirement accounts?", () => { const c = calc(), r = S.accounts.filter((a) => a.type && T[a.type].group === "ret").reduce((s, a) => s + a.bal, 0); return `${money(r)}, ${pct(r, c.assetTotal)}% of what you own. Most of it waits until 59½.`; }]];
function home(c) {
  if (!S.accounts.length) return `<div class="head"><h1>Home</h1></div><div class="card empty"><b>Nothing here yet</b><p>Add accounts in Wealth to see net worth by type.</p><button class="btn primary" data-go="wealth">Go to Wealth</button></div>`;
  const top = advice().out.filter((r) => r.act || r.gain).slice(0, 2);
  const saved = [S.lens, S.afterTax]; S.lens = "type"; S.afterTax = false; const cc = calc(); const b = bar(cc), lg = legend(cc, false); [S.lens, S.afterTax] = saved;
  return `<div class="head"><h1>Home</h1></div>
    <div class="card hero-nw"><div class="top"><div><small class="muted">Net worth</small><div class="big money">${money(cc.net)}</div></div><span class="spacer"></span><button class="btn plain" data-go="wealth" data-tab2="networth">Go deeper ${icon("chevron", 14)}</button></div>${b}${lg}</div>
    <div class="card" style="margin-bottom:12px"><div class="ch"><h3>${icon("ask", 14)} Ask about your accounts</h3></div><div class="chips">${ASKS.map(([q], i) => `<button class="chip" data-ask="${i}" aria-pressed="${S.asked === i}" style="min-height:34px;font-size:13px">${q}</button>`).join("")}</div>${S.asked != null ? `<p style="margin-top:10px">${esc(ASKS[S.asked][1]())}</p>` : ""}</div>
    ${top.length ? `<h2 class="sec-h">Top moves from your account mix</h2><div class="recs">${top.map(recCard).join("")}</div><p style="margin-top:8px"><button class="btn plain" data-go="wealth" data-tab2="advice">All advice ${icon("chevron", 14)}</button></p>` : ""}
    <p class="faint" style="margin-top:16px">The rest of Home (spending, pending, bills) is unchanged and left out of this mockup.</p>`;
}
function placeholder() {
  const n = NAV.find((x) => x[0] === S.view)?.[2] || "Settings";
  return `<div class="head"><h1>${n}</h1></div><div class="card empty"><b>${n} isn't part of this mockup</b><p>Look at Wealth and Home.</p><button class="btn" data-go="wealth">Back to Wealth</button></div>`;
}

// ---------- sheets ----------
function openSheet(s) { S.sheet = s; S.picker = false; renderSheet(); }
function closeSheet() { S.sheet = null; S.picker = false; const sh = $(".sheet", screen); if (!sh) return; sh.classList.add("out"); $(".sheet-scrim", screen)?.remove(); setTimeout(() => sh.remove(), 200); }
function renderSheet() {
  $$(".sheet, .sheet-scrim", screen).forEach((e) => e.remove());
  if (!S.sheet) return;
  const scrim = document.createElement("div"); scrim.className = "sheet-scrim"; scrim.dataset.act = "close";
  const sh = document.createElement("div"); sh.className = "sheet"; sh.setAttribute("role", "dialog"); sh.setAttribute("aria-modal", "true");
  sh.innerHTML = S.sheet.kind === "review" ? reviewSheet() : S.sheet.kind === "tag-em" ? tagSheet() : editSheet();
  sh.setAttribute("aria-label", $("h2", sh)?.textContent || "Account");
  screen.append(scrim, sh);
  ($("[autofocus]", sh) || $("button, input, select", sh))?.focus();
}
function picker(cur) {
  return `<div class="picker"><input class="inp" id="type-q" placeholder="Search types, like Roth or HSA" aria-label="Search types" autofocus>
    ${SECTIONS.map(([sec, g, list]) => `<div class="tg" data-sec><h4><i class="dot" style="background:var(${GROUPS[g === "ret" && sec === "Health and education" ? "ret" : g][1]})"></i>${sec}</h4><div class="opts">${list.map(([id, l]) => `<button type="button" class="chip" data-type="${id}" aria-pressed="${cur === id}">${l}</button>`).join("")}</div></div>`).join("")}</div>`;
}
const TAXWORD = { cash: "Interest is taxed each year", taxable: "Gains taxed when you sell", pre: "Taxed when you take it out", free: "Tax-free when used as intended", none: "No tax until sold", debt: "Interest you pay" };
const ACCESSWORD = { now: "Today", days: "In a few days", ret: "Mostly after 59½", hard: "Only by selling it", debt: "" };
function editSheet() {
  const d = S.sheet.draft, t = d.type ? T[d.type] : null;
  const typeBtn = `<button type="button" class="type-btn" id="type-btn" aria-expanded="${S.picker}">${t ? `<i class="dot" style="background:var(${GROUPS[t.group][1]})"></i>${t.label}<small>${t.sec}</small>` : `<i class="dot" style="background:var(--g-none)"></i>Pick a type<small>${d.guess ? "We think " + T[d.guess[0]].label : ""}</small>`}</button>`;
  let extra = "";
  if (t && cashTypes.includes(d.type)) extra = `<div class="field"><span>What it's for</span><div class="purpose" role="group" aria-label="What it's for">${[["spending", "Everyday spending"], ["emergency", "Emergency fund"], ["goal", "A goal"], ["general", "General savings"]].map(([k, l]) => `<button type="button" class="chip" data-purpose="${k}" aria-pressed="${d.purpose === k}">${l}</button>`).join("")}</div></div><label class="field"><span>Interest rate (APY %)</span><input type="number" step="0.01" min="0" data-f="apy" value="${d.apy ?? ""}" placeholder="0.01"></label>`;
  if (t && (WORKPLACE.includes(d.type) || IRA.includes(d.type) || ["hsa", "sep_ira", "simple_ira", "rollover_ira"].includes(d.type))) {
    const lim = WORKPLACE.includes(d.type) ? [LIMIT.work, LIMIT27.work, "Dec 31"] : IRA.includes(d.type) ? [LIMIT.ira, LIMIT27.ira, "Apr 15, 2027"] : d.type === "hsa" ? [LIMIT.hsa, LIMIT27.hsa, "Apr 15, 2027"] : d.type === "simple_ira" ? [LIMIT.simple, LIMIT27.simple, "Dec 31"] : null;
    extra = `${lim ? `<label class="field"><span>Put in for 2026 so far</span><input type="number" step="1" min="0" data-f="ytd" value="${d.ytd ?? 0}"></label><p class="faint">2026 limit ${money(lim[0])} (until ${lim[2]}), 2027 limit ${money(lim[1])}. Synced accounts fill this from transfers in.</p>` : d.type === "rollover_ira" ? `<p class="faint">Rollover IRAs usually hold old 401(k) money and take new money under the IRA limit.</p>` : ""}
      ${WORKPLACE.includes(d.type) ? `<div class="g2"><label class="field"><span>You put in (% of pay)</span><input type="number" step="1" min="0" data-f="contribPct" value="${d.contribPct ?? ""}"></label><label class="field"><span>Employer matches up to (%)</span><input type="number" step="0.5" min="0" data-f="matchPct" value="${d.matchPct ?? ""}"></label></div>` : ""}
      ${d.type === "hsa" ? `<label class="line"><span>Invested<small>Off means it sits in HSA cash</small></span><input type="checkbox" class="switch" data-f="invested" ${d.invested ? "checked" : ""}></label>` : ""}`;
  }
  if (t && t.group === "debt") extra = `<div class="g2"><label class="field"><span>APR %</span><input type="number" step="0.01" min="0" data-f="apr" value="${d.apr ?? ""}" placeholder="${DEFAULT_APR[d.type]}"></label>${d.type === "credit_card" ? `<label class="field"><span>Credit limit</span><input type="number" step="1" min="0" data-f="limit" value="${d.limit ?? ""}"></label>` : ""}</div>`;
  const facts = t ? `<dl class="facts"><dt>Counts in</dt><dd>${GROUPS[t.group][0]}</dd>${t.group !== "debt" ? `<dt>Tax</dt><dd>${TAXWORD[t.tax]}</dd><dt>Spendable</dt><dd>${ACCESSWORD[t.access]}</dd>` : `<dt>Advice</dt><dd>Paid off highest rate first</dd>`}</dl>` : "";
  return `<h2>${d.id ? esc(d.name) : "Add account"}</h2><button class="btn x" data-act="close" aria-label="Close">${icon("close", 16)}</button>
    <label class="field"><span>Name</span><input type="text" data-f="name" value="${esc(d.name)}" ${d.id ? "" : "autofocus"}></label>
    <div class="field"><span>Type</span>${typeBtn}</div>
    ${S.picker ? picker(d.type) : `${facts}
    <label class="field"><span>${t && t.group === "prop" ? "Value today" : "Balance"}</span><input type="number" step="0.01" data-f="bal" value="${t && t.group === "debt" ? -d.bal : d.bal}" ${d.sync ? "disabled" : ""}></label>${d.sync ? `<p class="faint">${icon("sync", 11)} Synced from ${esc(d.inst || "your bank")}</p>` : ""}
    ${extra}
    <div style="display:flex;gap:8px;margin-top:4px">${d.id ? `<button class="btn" data-act="delete" style="color:var(--bad)">Delete</button>` : ""}<span class="spacer"></span><button class="btn" data-act="close">Cancel</button><button class="btn primary" data-act="save" ${d.type ? "" : "disabled"}>Save</button></div>`}`;
}
function reviewSheet() {
  const un = S.accounts.filter((a) => !a.type);
  return `<h2>What are these accounts?</h2><button class="btn x" data-act="close" aria-label="Close">${icon("close", 16)}</button>
    <p class="muted">Your bank didn't say. We guessed from the names; change any that are wrong.</p>
    <div class="review">${un.map((a) => `<div class="rv"><div class="line"><b>${esc(a.name)}</b><span class="money">${money(a.bal)}</span></div><div class="guess">${esc(a.inst)} · guessed ${T[a.guess[0]].label} because ${a.guess[1]}</div>
      <select data-rv="${a.id}" aria-label="Type for ${esc(a.name)}">${SECTIONS.map(([sec, , list]) => `<optgroup label="${sec}">${list.map(([id, l]) => `<option value="${id}" ${a.guess[0] === id ? "selected" : ""}>${l}</option>`).join("")}</optgroup>`).join("")}</select>
      ${a.guess[0] === "hysa" ? `<label class="line"><span>This is my emergency fund</span><input type="checkbox" class="switch" data-rvem="${a.id}" checked></label>` : ""}</div>`).join("")}</div>
    <div style="display:flex;gap:8px"><span class="spacer"></span><button class="btn" data-act="close">Later</button><button class="btn primary" data-act="confirm-types">Confirm ${un.length}</button></div>`;
}
function tagSheet() {
  const c = S.accounts.filter((a) => cashTypes.includes(a.type) && a.type !== "checking");
  return `<h2>Pick your emergency fund</h2><button class="btn x" data-act="close" aria-label="Close">${icon("close", 16)}</button><p class="muted">The advice measures this account against ${ME.months} months of essentials (${money(ME.essentials * ME.months)}).</p>
    <div class="review">${c.map((a) => `<button class="row-a" data-tagem="${a.id}" style="border:.5px solid var(--line-strong);border-radius:12px;padding:12px;margin:0;width:100%"><span class="nm">${esc(a.name)} ${typeChip(a)}</span><b class="money">${money(a.bal)}</b><small>${detail(a)}</small></button>`).join("") || `<p class="faint">Add a savings account first.</p>`}</div>`;
}

// ---------- main render ----------
function render() {
  const c = calc();
  const inner = S.view === "wealth" ? wealth(c) : S.view === "home" ? home(c) : placeholder();
  const keep = $("#main", screen)?.scrollTop || 0;
  screen.innerHTML = shell(inner);
  $("#main", screen).scrollTop = keep;
  const on = $(`.side [data-go="${S.view}"]`, screen), pill = $("#nav-pill", screen);
  if (on && pill) pill.style.top = on.offsetTop + "px"; else if (pill) pill.style.display = "none";
  frame(() => $$("[data-w]", screen).forEach((el) => (el.style.width = el.dataset.w + "%")));
  if (S.sheet) renderSheet();
  for (const [k, v] of Object.entries({ data: S.data, view: S.view, tab: S.tab, lens: S.lens })) store.set(k, v);
}
function toast(msg, undo = false) {
  $$(".toast", screen).forEach((t) => t.remove());
  const t = document.createElement("div"); t.className = "toast"; t.setAttribute("role", "status");
  t.innerHTML = icon("check", 16) + esc(msg) + (undo ? ` <button class="btn small plain" data-act="undo" style="color:inherit;text-decoration:underline">Undo</button>` : "");
  screen.append(t);
  setTimeout(() => { t.classList.add("out"); setTimeout(() => t.remove(), 300); }, 4200);
}

// ---------- events ----------
screen.addEventListener("click", (e) => {
  const b = e.target.closest("button, [data-act]");
  if (!b) return;
  const d = b.dataset;
  if (d.go) { S.view = d.go; if (d.tab2) S.tab = d.tab2; S.sheet = null; render(); $("#main", screen).scrollTop = 0; return; }
  if (d.tab) { S.tab = d.tab; render(); return; }
  if (d.lens) { S.lens = d.lens; render(); return; }
  if (d.ask) { S.asked = S.asked === +d.ask ? null : +d.ask; render(); return; }
  if (d.edit) { const a = find(d.edit); openSheet({ kind: "edit", draft: { ...a } }); return; }
  if (d.tagem) { apply(`${find(d.tagem).name} is now your emergency fund`, () => { for (const a of S.accounts) if (a.purpose === "emergency") a.purpose = "general"; find(d.tagem).purpose = "emergency"; }); closeSheet(); return; }
  if (b.id === "type-btn") { S.picker = !S.picker; renderSheet(); return; }
  if (d.type) { const dr = S.sheet.draft, was = dr.type; dr.type = d.type; if (cashTypes.includes(d.type) && !dr.purpose) dr.purpose = "general"; if (d.type === "hysa" && (dr.apy == null || dr.apy < 1)) dr.apy = TOP_APY; if ((T[d.type].group === "debt") !== (was && T[was].group === "debt")) dr.bal = -Math.abs(dr.bal) * (T[d.type].group === "debt" ? 1 : -1); S.picker = false; renderSheet(); return; }
  if (d.purpose) { S.sheet.draft.purpose = d.purpose; renderSheet(); return; }
  const a = d.act;
  if (!a) return;
  if (a === "close") return closeSheet();
  if (a === "undo") { if (S.undo) { S.accounts = JSON.parse(S.undo); S.undo = null; render(); toast("Undone"); } return; }
  if (a === "add") return openSheet({ kind: "edit", draft: { name: "", type: "", bal: 0, apy: null } });
  if (a === "connect") return toast("In the app this opens Connect a bank");
  if (a === "save") {
    const dr = S.sheet.draft; if (!dr.type) return;
    if (T[dr.type].group === "debt") dr.bal = -Math.abs(dr.bal); else dr.bal = Math.abs(dr.bal);
    if (!dr.name.trim()) dr.name = T[dr.type].label;
    if (dr.purpose === "emergency") for (const x of S.accounts) if (x.id !== dr.id && x.purpose === "emergency" && !cashTypes.includes(dr.type)) x.purpose = "general";
    if (!cashTypes.includes(dr.type)) dr.purpose = "";
    const isNew = !dr.id; if (isNew) dr.id = "n" + Date.now();
    closeSheet();
    apply(isNew ? `Added ${dr.name}` : `Saved. Net worth and advice updated`, () => { if (isNew) S.accounts.push(dr); else S.accounts[S.accounts.findIndex((x) => x.id === dr.id)] = dr; });
    frame(() => $("#row-" + dr.id, screen)?.classList.add("chg"));
    return;
  }
  if (a === "delete") { const id = S.sheet.draft.id; closeSheet(); apply("Deleted", () => (S.accounts = S.accounts.filter((x) => x.id !== id))); return; }
  if (a === "confirm-types") {
    const sel = $$("[data-rv]", screen).map((s) => [s.dataset.rv, s.value]), em = $$("[data-rvem]", screen).map((s) => [s.dataset.rvem, s.checked]);
    const orig = Object.fromEntries(BASE().map((x) => [x.id, x.name]));
    closeSheet();
    apply(`${sel.length} accounts sorted. Advice updated`, () => { for (const [id, t] of sel) { const x = find(id); x.type = t; x.name = orig[id] || x.name; if (cashTypes.includes(t)) x.purpose = "general"; } for (const [id, on] of em) if (on) find(id).purpose = "emergency"; });
    return;
  }
  act(a);
});
screen.addEventListener("input", (e) => {
  const el = e.target;
  if (el.id === "type-q") { const q = el.value.toLowerCase().trim(); for (const c of $$("[data-type]", screen)) c.hidden = q && !(c.textContent.toLowerCase().includes(q) || c.dataset.type.includes(q)); for (const g of $$("[data-sec]", screen)) g.hidden = !$$("[data-type]", g).some((c) => !c.hidden); return; }
  if (el.dataset.f && S.sheet?.draft) { const f = el.dataset.f; S.sheet.draft[f] = el.type === "checkbox" ? el.checked : el.type === "number" ? (el.value === "" ? null : +el.value) : el.value; if (f === "bal" && S.sheet.draft.type && T[S.sheet.draft.type].group === "debt") S.sheet.draft.bal = -Math.abs(+el.value); }
  if (el.id === "tax-rate") { S.taxRate = Math.max(0, Math.min(50, +el.value || 0)); clearTimeout(S.rt); S.rt = setTimeout(() => { render(); $("#tax-rate", screen)?.focus(); }, 500); }
});
screen.addEventListener("change", (e) => { if (e.target.id === "after-tax") { S.afterTax = e.target.checked; render(); } });
screen.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && S.sheet) { if (S.picker) { S.picker = false; renderSheet(); } else closeSheet(); }
  if (e.key === "Enter" && e.target.id === "type-q") { const first = $$("[data-type]", screen).find((c) => !c.hidden); first?.click(); }
});
screen.addEventListener("mouseover", (e) => { const k = e.target.closest("[data-k]")?.dataset.k; $$(".stack-bar > i", screen).forEach((i) => i.classList.toggle("hl", !!k && i.dataset.k === k)); });

// ---------- mockup toolbar ----------
function seg(id, attr, val, cb) {
  const g = $(id);
  const set = (v) => { for (const b of $$("button", g)) b.setAttribute("aria-pressed", b.dataset[attr] === v); };
  set(val);
  g.addEventListener("click", (e) => { const b = e.target.closest("button"); if (!b) return; set(b.dataset[attr]); cb(b.dataset[attr]); });
}
seg("#data-seg", "data", S.data, (v) => { S.data = v; S.accounts = dataset(v); S.undo = null; S.sheet = null; if (v === "untyped") S.tab = "accounts"; render(); });
seg("#device-seg", "device", store.get("device", "desktop"), (v) => { device.dataset.device = v; store.set("device", v); render(); });
seg("#scheme-seg", "scheme", store.get("scheme", "auto"), (v) => { device.dataset.scheme = v; store.set("scheme", v); });
device.dataset.device = store.get("device", "desktop"); device.dataset.scheme = store.get("scheme", "auto");
$("#restart").addEventListener("click", () => { S.accounts = dataset(S.data); S.undo = null; S.sheet = null; S.view = "wealth"; S.tab = "accounts"; S.lens = "type"; S.afterTax = false; S.asked = null; render(); });
render();
}
