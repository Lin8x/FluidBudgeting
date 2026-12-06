// Mockup only: simulates the upgraded onboarding and the proposed motion around the app.
// Everything here is made up. Nothing calls the real app, and nothing here ships.
{
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const screen = $("#screen"), device = $("#device"), notes = $("#notes");
const store = { get(k, d) { try { return localStorage.getItem("fbm." + k) ?? d; } catch { return d; } }, set(k, v) { try { localStorage.setItem("fbm." + k, v); } catch {} } };

// ---------- icons (paths from web/src/components/Icon.svelte) ----------
const P = {
  overview: "M3 10.5 10 4l7 6.5M5 9v7h4v-4h2v4h4V9", transactions: "M4 6h12M4 10h12M4 14h8",
  target: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 6.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM10 9.8v.4",
  accounts: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14", sparkle: "M10 3l1.6 4.4L16 9l-4.4 1.6L10 15l-1.6-4.4L4 9l4.4-1.6z",
  settings: "M10 3.5v2M10 14.5v2M3.5 10h2M14.5 10h2M5.4 5.4l1.4 1.4M13.2 13.2l1.4 1.4M5.4 14.6l1.4-1.4M13.2 6.8l1.4-1.4M10 7.4a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2z",
  lock: "M6 9V6.5a4 4 0 0 1 8 0V9M4.5 9h11v8h-11z", sync: "M15.5 7.5A6 6 0 0 0 4.6 7M4.5 12.5A6 6 0 0 0 15.4 13M15.5 3.5v4h-4M4.5 16.5v-4h4",
  fingerprint: "M6 15.5c.8-1.6 1-3.3 1-5.5a3 3 0 0 1 6 0c0 2 0 4.2-.8 6M4.3 12.5c.4-1 .7-2 .7-3.5a5 5 0 0 1 10 0c0 1.5 0 3-.3 4.5M10 10c0 2.6-.3 4.6-1.4 6.5",
  face: "M4 7V5.5A1.5 1.5 0 0 1 5.5 4H7M13 4h1.5A1.5 1.5 0 0 1 16 5.5V7M16 13v1.5a1.5 1.5 0 0 1-1.5 1.5H13M7 16H5.5A1.5 1.5 0 0 1 4 14.5V13M7.5 8v1M12.5 8v1M10 8.5V11H9M7.5 13c1.4 1 3.6 1 5 0",
  user: "M10 3.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM4 16.5c.8-3 3.2-4.5 6-4.5s5.2 1.5 6 4.5", bank: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14",
  import: "M10 3v9M6.5 8.5 10 12l3.5-3.5M4 14v2.5h12V14", edit: "M12.5 4.5l3 3L8 15H5v-3z",
  piggy: "M4 10a6 4.5 0 0 1 11.5-1.5H17v3h-1.5a6 4.5 0 0 1-2 2.3V16h-2.5v-1.5h-3V16H5.5v-2.5A4.5 4.5 0 0 1 4 10zM8 6.5h3M13 9.5v.2",
  check: "M4.5 10.5 8 14l7.5-8", warn: "M10 3 17.5 16h-15zM10 8v3.5M10 13.8v.2", info: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 9v4.5M10 6.5v.2",
  back: "M12.5 4.5 7 10l5.5 5.5", chevron: "M7.5 4.5 13 10l-5.5 5.5", close: "M5 5l10 10M15 5 5 15",
  eye: "M2 10s3-5.5 8-5.5S18 10 18 10s-3 5.5-8 5.5S2 10 2 10zm8-2.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
  shield: "M10 2.5 16 5v5c0 4-3 6.5-6 7.5-3-1-6-3.5-6-7.5V5z", house: "M3 10 10 3.5l7 6.5M5 8.5V16.5h10V8.5M8.5 16.5v-4h3v4",
  card: "M2.5 5h15v10h-15zM2.5 8.5h15M5.5 12h3", globe: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM3 10h14M10 3c2 2 3 4.5 3 7s-1 5-3 7M10 3c-2 2-3 4.5-3 7s1 5 3 7",
  flag: "M5 17V3.5M5 4h9l-2 3 2 3H5", trend: "M3 14l4-4 3 3 7-7M13 6h4v4", chart: "M3 16.5h14M5.5 13.5v-4M9 13.5V6M12.5 13.5v-6M16 13.5V4",
  plane: "M3 11l14-6-4 12-3-5zM10 12l7-7", device: "M3 5h14v9H3zM1.5 16.5h17", cart: "M3 4h2l2 9h8l2-6H6M8 16.5v.2M14 16.5v.2",
  plus: "M10 4v12M4 10h12", cup: "M4 7h10v4a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4zM14 8h1.5a2 2 0 0 1 0 4H14", bolt: "M11 2.5 4.5 11H10l-1 6.5L15.5 9H10z",
  bus: "M5 3.5h10v11H5zM5 10h10M7 14.5v2M13 14.5v2M7.5 12.2v.1M12.5 12.2v.1", play: "M6 4.5v11l9-5.5z",
};
const icon = (n, s = 18, cls = "") => `<svg class="ico ${cls}" width="${s}" height="${s}" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${P[n] || P.info}"/></svg>`;
const money = (n, dp = 0) => (n < 0 ? "−" : "") + "$" + Math.abs(n).toLocaleString("en-US", { minimumFractionDigits: dp, maximumFractionDigits: dp });
const reduced = () => document.body.classList.contains("reduce") || matchMedia("(prefers-reduced-motion: reduce)").matches;
const narrow = () => screen.clientWidth <= 760;
let epoch = 0; // bumped on Start over and on leaving the wizard, so pending timers from an old run do nothing
const later = (fn, ms) => { const e = epoch; setTimeout(() => e === epoch && fn(), reduced() ? Math.min(ms, 60) : ms); };
const frame = (fn) => requestAnimationFrame(() => requestAnimationFrame(fn));
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

// Count a number from where it was to where it is (data-count), formatted per data-fmt.
function countUps(root = screen) {
  for (const el of $$("[data-count]", root)) {
    const to = +el.dataset.count, from = +(el.dataset.v ?? 0), dp = +(el.dataset.dp || 0);
    const fmt = el.dataset.fmt === "pct" ? (v) => Math.round(v) + "%" : (v) => money(v, dp);
    el.dataset.v = to;
    if (reduced() || from === to) { el.textContent = fmt(to); continue; }
    const t0 = performance.now(), dur = 800;
    const step = (t) => { const k = Math.min(1, (t - t0) / dur), e = 1 - (1 - k) ** 3; el.textContent = fmt(from + (to - from) * e); if (k < 1) requestAnimationFrame(step); };
    requestAnimationFrame(step);
  }
}
// Widths and arcs set after paint, so they grow from zero.
function growIn(root = screen) {
  frame(() => {
    for (const el of $$("[data-w]", root)) el.style.width = el.dataset.w + "%";
    for (const el of $$("[data-grow]", root)) el.style.flexGrow = el.dataset.grow;
    for (const el of $$("[data-arc]", root)) el.style.strokeDashoffset = 100 - Math.min(100, +el.dataset.arc);
    for (const el of $$("[data-left]", root)) el.style.left = el.dataset.left + "%";
  });
}
function toast(msg, ic = "check") {
  $$(".toast", screen).forEach((t) => t.remove());
  const t = document.createElement("div");
  t.className = "toast"; t.setAttribute("role", "status"); t.innerHTML = icon(ic, 16) + esc(msg);
  screen.append(t);
  setTimeout(() => { t.classList.add("out"); setTimeout(() => t.remove(), 300); }, 2600);
}
function confetti(x, y) {
  if (reduced()) return;
  const cols = ["var(--s1)", "var(--s2)", "var(--s3)", "var(--good)", "var(--accent)", "#f5c542"];
  for (let i = 0; i < 34; i++) {
    const c = document.createElement("i");
    c.className = "confetti"; c.style.left = x + "px"; c.style.top = y + "px"; c.style.background = cols[i % cols.length];
    screen.append(c);
    const a = Math.random() * Math.PI * 2, d = 80 + Math.random() * 130;
    const dx = Math.cos(a) * d, dy = Math.sin(a) * d * 0.7 - 60;
    c.animate([{ transform: "translate(0,0) rotate(0)", opacity: 1 }, { transform: `translate(${dx}px,${dy}px) rotate(${Math.random() * 360}deg)`, opacity: 1, offset: 0.55 }, { transform: `translate(${dx * 1.15}px,${dy + 150}px) rotate(${Math.random() * 720}deg)`, opacity: 0 }],
      { duration: 1200 + Math.random() * 500, easing: "cubic-bezier(.2,.7,.4,1)" }).onfinish = () => c.remove();
  }
}
function placePill(seg) {
  let pill = $(".pill", seg);
  if (!pill) { pill = document.createElement("span"); pill.className = "pill"; seg.prepend(pill); }
  const on = $("[aria-pressed=true]", seg);
  if (!on) return;
  pill.style.left = on.offsetLeft + "px"; pill.style.width = on.offsetWidth + "px";
}

// ---------- made-up reference data ----------
const PLACES = {
  TX: { name: "Texas", cities: { Austin: [1540, 68000], Dallas: [1480, 66000], Houston: [1290, 61000] } },
  CA: { name: "California", cities: { "San Diego": [2380, 82000], Sacramento: [1720, 74000] } },
  NY: { name: "New York", cities: { "New York City": [3150, 79000], Buffalo: [1080, 56000] } },
  WA: { name: "Washington", cities: { Seattle: [2210, 92000], Spokane: [1190, 58000] } },
  FL: { name: "Florida", cities: { Miami: [2350, 63000], Orlando: [1620, 57000] } },
};
const SPLITS = [
  ["50/30/20", 50, 30, 20, "The classic: half for needs, a little fun, a fifth saved."],
  ["60/20/20", 60, 20, 20, "For high-rent cities where needs take more."],
  ["70/20/10", 70, 20, 10, "A gentler start when money is tight."],
  ["40/30/30", 40, 30, 30, "Saving hard for a house, FIRE or a big goal."],
  ["custom", 0, 0, 0, "Set your own mix with sliders."],
];
const GOALS = [
  ["emergency", "Emergency fund", "piggy"], ["card", "Pay off a card", "card"], ["house", "House down payment", "house"],
  ["trip", "A trip", "plane"], ["retire", "Retirement boost", "trend"], ["none", "Nothing yet", "close"],
];
const NAV = [["home", "overview", "Home", "Net worth, what you've spent and anything that needs a look."], ["activity", "transactions", "Activity", "Spending by category and every transaction."],
  ["plan", "target", "Plan", "Budgets, goals and automating your split."], ["wealth", "accounts", "Wealth", "Accounts, investments, a portfolio plan and your forecast."],
  ["insights", "sparkle", "Insights", "Tips, the economy where you live and a moving calculator."]];

// ---------- page state ----------
const S = { tab: "onboarding", scheme: store.get("scheme", "auto"), device: store.get("device", innerWidth < 700 ? "phone" : "desktop") };
const fresh = () => ({
  phase: "vault", mode: "own", i: 0, dir: "fwd", pass: "", pass2: "", show: false, vaultErr: "", busy: false,
  bio: false, about: { state: "TX", city: "Austin", age: "29", household: "1", children: "0", income: "72,000" }, aboutErr: {},
  conn: { via: "simplefin", st: "idle", token: "", file: "" }, split: "50/30/20", custom: [55, 25, 20], goal: "emergency", prices: true, currency: "USD", tour: 0,
});
let OB = fresh();
const H = { period: "month", state: "loaded", view: "home", goal: 6280, synced: false, sheet: null };

// ---------- toolbar ----------
function syncBar() {
  for (const [id, key] of [["tab-seg", "tab"], ["device-seg", "device"], ["scheme-seg", "scheme"]])
    for (const b of $$("button", $("#" + id))) b.setAttribute("aria-pressed", b.dataset[key] === S[key]);
  device.dataset.device = S.device; device.dataset.scheme = S.scheme;
  $$(".bar .seg").forEach(placePill);
}
$(".bar").addEventListener("click", (e) => {
  const b = e.target.closest("button"); if (!b) return;
  if (b.dataset.tab) { location.hash = b.dataset.tab; return; }
  if (b.dataset.device) { S.device = b.dataset.device; store.set("device", S.device); syncBar(); setTimeout(render, 30); }
  if (b.dataset.scheme) { S.scheme = b.dataset.scheme; store.set("scheme", S.scheme); syncBar(); }
  if (b.id === "restart") { epoch++; OB = fresh(); Object.assign(H, { period: "month", state: "loaded", view: "home", goal: 6280, synced: false, sheet: null }); render(); }
});
$("#reduce").addEventListener("change", (e) => { document.body.classList.toggle("reduce", e.target.checked); });
addEventListener("hashchange", route);
addEventListener("resize", () => { $$(".seg").forEach(placePill); if (OB.phase === "tour" && S.tab === "onboarding") placeTour(); });
function route() {
  epoch++; OB.busy = false; if (OB.conn.st === "busy") OB.conn.st = "idle"; if (H.state === "loading") H.state = "loaded";
  S.tab = location.hash === "#motion" ? "motion" : "onboarding"; syncBar(); render(); }

function render() {
  screen.innerHTML = "";
  if (S.tab === "motion") { renderApp(); notesMotion(); return; }
  if (OB.phase === "vault") renderVault();
  else if (OB.phase === "wizard") renderWizard();
  else { renderApp(); if (OB.phase === "tour") startTour(); }
  notesOnboarding();
}

// ---------- vault ----------
function strength(p) {
  if (!p) return [0, ""];
  let s = (p.length >= 8) + (p.length >= 12) + (/[a-z]/.test(p) && /[A-Z]/.test(p)) + /[\d\W_]/.test(p) + (p.length >= 16);
  s = Math.max(1, Math.min(4, s - (p.length < 8 ? 1 : 0)));
  return [s, ["", "Weak", "Okay", "Strong", "Very strong"][s]];
}
function renderVault() {
  const [s, label] = strength(OB.pass);
  const col = ["", "var(--bad)", "var(--warn)", "var(--good)", "var(--good)"][s];
  screen.innerHTML = `<div class="vault"><form class="vault-in" data-form="vault" novalidate>
    <svg class="logo" viewBox="0 0 40 40" aria-hidden="true"><rect width="40" height="40" rx="10" fill="#1769e0"/><rect class="bar-r" x="11" y="16" width="5" height="12" rx="2" fill="#fff"/><rect class="bar-r" x="18" y="12" width="5" height="16" rx="2" fill="#fff"/><rect class="bar-r" x="25" y="8" width="5" height="20" rx="2" fill="#fff"/><path d="M4 30c6-4 12 2 18-1s10-4 14-2v13H4z" fill="#2ed3a0"/></svg>
    <h1 style="font-size:24px">FluidBudgeting</h1>
    <p class="muted">Choose a passphrase to encrypt your budget.</p>
    <div style="position:relative"><input class="inp ${OB.vaultErr === "short" ? "err" : ""}" style="width:100%;padding-right:44px" id="pass" data-in="pass" type="${OB.show ? "text" : "password"}" placeholder="Passphrase" value="${esc(OB.pass)}" autocomplete="new-password" aria-label="Passphrase" aria-describedby="vault-msg">
      <button type="button" class="btn plain" data-act="showpass" style="position:absolute;right:2px;top:3px;width:40px;padding:0" aria-label="${OB.show ? "Hide" : "Show"} passphrase">${icon("eye", 18)}</button></div>
    <div class="strength" aria-hidden="true">${[1, 2, 3, 4].map((k) => `<i style="${k <= s ? "background:" + col : ""}"></i>`).join("")}</div>
    <input class="inp ${OB.vaultErr === "match" ? "err" : ""}" id="pass2" data-in="pass2" type="${OB.show ? "text" : "password"}" placeholder="Same passphrase again" value="${esc(OB.pass2)}" autocomplete="new-password" aria-label="Confirm passphrase">
    <p class="faint" id="vault-msg" style="${OB.vaultErr ? "color:var(--bad)" : ""}">${OB.vaultErr === "short" ? "Use at least 8 characters. A few random words work well." : OB.vaultErr === "match" ? "Those two don't match yet." : label ? `${label}. Everything is encrypted with this passphrase on this device. It can't be recovered if you forget it.` : "Everything is encrypted with this passphrase on this device. It can't be recovered if you forget it."}</p>
    <div class="grid2" role="radiogroup" aria-label="What to start with">
      <label class="choice"><input type="radio" name="mode" value="own" data-in="mode" ${OB.mode === "own" ? "checked" : ""}><span><b>My own budget</b><small>Empty and ready for your accounts.</small></span></label>
      <label class="choice"><input type="radio" name="mode" value="sample" data-in="mode" ${OB.mode === "sample" ? "checked" : ""}><span><b>Sample data</b><small>Made-up numbers to look around.</small></span></label>
    </div>
    <button class="btn primary big" ${OB.busy ? "disabled" : ""}>${OB.busy ? icon("sync", 16, "spin") + " Encrypting your vault…" : icon("lock", 16) + " Create encrypted vault"}</button>
    <p class="faint" style="display:flex;gap:6px;justify-content:center;align-items:center">${icon("shield", 14)} Encrypted on this device. No account, no tracking.</p>
  </form></div>`;
}

// ---------- onboarding wizard ----------
const steps = () => OB.mode === "sample" ? ["welcome", "done"] : ["welcome", "unlock", "about", "connect", "split", "goal", "done"];
const NAMES = { welcome: "Welcome", get unlock() { return bioName(); }, about: "About you", connect: "Bring in your money", split: "Split your pay", goal: "First goal", done: "All set" };
const bioName = () => (S.device === "phone" ? "Face ID" : "Touch ID");
const place = () => PLACES[OB.about.state].cities[OB.about.city] || Object.values(PLACES[OB.about.state].cities)[0];
const income = () => parseFloat(String(OB.about.income).replace(/[^0-9.]/g, "")) || 0;
const takeHome = () => Math.round(((income() || 60000) * 0.73) / 12 / 10) * 10;
const mix = () => { if (OB.split === "custom") return OB.custom; const p = SPLITS.find((x) => x[0] === OB.split); return [p[1], p[2], p[3]]; };

function renderWizard() {
  const list = steps(), step = list[OB.i];
  screen.innerHTML = `<div class="ob" data-step="${step}">
    <div class="ob-left">
      <div class="ob-top">
        <button class="btn back" data-act="back" aria-label="Back" ${OB.i ? "" : "hidden"}>${icon("back", 16)}</button>
        <div class="prog"><div class="prog-track" role="progressbar" aria-valuemin="1" aria-valuemax="${list.length}" aria-valuenow="${OB.i + 1}" aria-label="Setup progress"><div class="prog-fill" data-w="${((OB.i + 1) / list.length) * 100}" style="width:${(OB.i / list.length) * 100}%"></div></div>
          <span class="prog-label">Step ${OB.i + 1} of ${list.length} · ${NAMES[step]}</span></div>
        <button class="btn plain small" data-act="skipall">Skip intro</button>
      </div>
      <div class="ob-body"><div class="pane ${OB.dir === "back" ? "enter-back" : "enter-fwd"}" id="pane">${LEFT[step]()}</div></div>
      <div class="ob-foot">${FOOT[step]()}</div>
    </div>
    <div class="ob-right" aria-hidden="true"><div class="vis" id="pic">${PIC[step]()}</div></div>
  </div>`;
  growIn(); countUps();
  if (step === "done") later(() => { const r = $(".done-check", screen)?.getBoundingClientRect(), s = screen.getBoundingClientRect(); if (r) confetti(r.left - s.left + r.width / 2, r.top - s.top + r.height / 2); }, 350);
  const f = $("#pane input, #pane select", screen); if (f && !narrow() && step !== "connect") f.focus({ preventScroll: true });
}
function updatePic() { const pic = $("#pic", screen); if (!pic) return; const step = steps()[OB.i]; pic.innerHTML = PIC[step](); growIn(pic); countUps(pic); }
function go(d) {
  const n = steps().length;
  OB.dir = d > 0 ? "fwd" : "back";
  if (OB.i + d >= n) { epoch++; OB.phase = "tour"; OB.tour = 0; render(); return; }
  OB.i = Math.max(0, OB.i + d); renderWizard(); notesOnboarding();
}

const LEFT = {
  welcome: () => `<span class="badge">${icon("sparkle", 26)}</span>
    <h1 id="ob-title">Welcome to FluidBudgeting</h1>
    <p class="lede">${OB.mode === "sample" ? "You're exploring with made-up sample data. Here's a quick look around before you dive in." : "A private budget that fills itself in. A minute of setup and it works for you from day one."}</p>
    <ul class="points">
      <li><span class="pi">${icon("lock")}</span><span><b>Locked and private.</b> Everything is encrypted on your device. Nobody else, including us, can see it.</span></li>
      <li><span class="pi">${icon("sync")}</span><span><b>Keeps itself up to date.</b> Connect your banks once and transactions, balances and prices refresh on their own.</span></li>
      <li><span class="pi">${icon("target")}</span><span><b>Tells you what to do next.</b> Budgets, goals, a split like 50/30/20 and plain-language tips.</span></li>
    </ul>`,
  unlock: () => `<span class="badge">${icon(S.device === "phone" ? "face" : "fingerprint", 26)}</span>
    <h1>Unlock with ${bioName()}</h1>
    <p class="lede">Open your budget with a glance or a touch instead of typing your passphrase. Your passphrase still works, and is still needed after a restart.</p>
    <p class="faint">${OB.bio ? `${bioName()} is on.` : "You can turn this on or off any time in Settings → Security."}</p>`,
  about: () => {
    const e = OB.aboutErr, a = OB.about;
    const cities = Object.keys(PLACES[a.state].cities);
    return `<span class="badge">${icon("user", 26)}</span>
    <h1>About you</h1>
    <p class="lede">Your city, age and income let FluidBudgeting check your salary, show local prices and suggest an investing mix. Watch what each answer unlocks.</p>
    <form class="pane" style="gap:10px" data-form="about" novalidate>
      <div class="grid2">
        <label class="field"><span>State</span><select data-in="state">${Object.entries(PLACES).map(([k, v]) => `<option value="${k}" ${k === a.state ? "selected" : ""}>${v.name}</option>`).join("")}</select></label>
        <label class="field"><span>City</span><select data-in="city">${cities.map((c) => `<option ${c === a.city ? "selected" : ""}>${esc(c)}</option>`).join("")}<option value="">Somewhere else in the state</option></select></label>
      </div>
      <div class="grid3">
        <label class="field ${e.age ? "err" : ""}"><span>Age</span><input data-in="age" inputmode="numeric" value="${esc(a.age)}" aria-invalid="${!!e.age}"><span class="msg">${e.age || ""}</span></label>
        <label class="field"><span>Household</span><input data-in="household" inputmode="numeric" value="${esc(a.household)}"></label>
        <label class="field"><span>Children</span><input data-in="children" inputmode="numeric" value="${esc(a.children)}"></label>
      </div>
      <label class="field"><span>Yearly income before tax</span><input data-in="income" inputmode="decimal" value="${esc(a.income)}" placeholder="Blank: estimate from deposits"></label>
      <p class="faint">Stored encrypted on your device and only synced to your own devices.</p>
      <button hidden></button>
    </form>`;
  },
  connect: () => {
    const c = OB.conn;
    const opt = (v, ic, t, d) => `<label class="choice"><input type="radio" name="via" value="${v}" data-in="via" ${c.via === v ? "checked" : ""}><span><b>${t}</b><small>${d}</small></span><span class="ci">${icon(ic, 20)}</span></label>`;
    let detail = "";
    if (c.via === "simplefin") detail = c.st === "done" ? `<p class="muted" style="display:flex;gap:8px;align-items:center;color:var(--good)">${icon("check")} Connected 3 accounts and 214 transactions.</p>` : `
      <form class="pane" style="gap:8px" data-form="token" novalidate>
        <p class="faint">Get a setup token from SimpleFIN Bridge (about $15 a year, US and Canada) and paste it here. Tip for this mockup: type <b>fail</b> to see the error.</p>
        <input class="inp ${c.st === "error" ? "err" : ""}" id="token" data-in="token" type="password" placeholder="SimpleFIN setup token" value="${esc(c.token)}" aria-label="SimpleFIN setup token" autocomplete="off">
        ${c.st === "error" ? `<div class="err-box" role="alert">${icon("warn")}<span><b>That token didn't work.</b> It may have been used already. Make a new one in SimpleFIN Bridge and paste it again.</span></div>` : ""}
        <button class="btn primary" ${!c.token || c.st === "busy" ? "disabled" : ""}>${c.st === "busy" ? icon("sync", 16, "spin") + " Connecting…" : "Connect"}</button>
      </form>`;
    else if (c.via === "file") detail = c.st === "done" ? `<p class="muted" style="display:flex;gap:8px;align-items:center;color:var(--good)">${icon("check")} Imported 214 transactions from ${esc(c.file)}.</p>` : c.st === "busy" ? `<p class="muted" style="display:flex;gap:8px;align-items:center">${icon("sync", 16, "spin")} Reading ${esc(c.file)}…</p>` : `
      <label class="drop" data-drop>${icon("import", 24)}<b>Drop a CSV, OFX or QFX file</b><span class="faint">or click to choose one. Any file works in this mockup.</span><input type="file" data-in="file" hidden></label>`;
    else detail = `<p class="faint">You'll start empty and add accounts under Wealth → Accounts. Bank sync can be turned on later.</p>`;
    return `<span class="badge">${icon("bank", 26)}</span>
    <h1>Bring in your money</h1>
    <p class="lede">Pick how transactions get into FluidBudgeting. You can add more ways later.</p>
    <div class="choices" role="radiogroup" aria-label="How to bring in transactions">
      ${opt("simplefin", "sync", "Connect your banks", "Automatic, every few hours, through SimpleFIN Bridge.")}
      ${opt("file", "import", "Import a file", "A CSV, OFX or QFX export from your bank.")}
      ${opt("hand", "edit", "Add by hand", "Start empty and type what you spend.")}
    </div>
    <div id="conn-detail" class="pane" style="gap:8px">${detail}</div>`;
  },
  split: () => {
    const [n, w, s] = OB.custom;
    return `<span class="badge">${icon("piggy", 26)}</span>
    <h1>How do you want to split your pay?</h1>
    <p class="lede">This sets your budgets and the automatic transfers. Change it any time under Plan → Automate.</p>
    <div class="choices" role="radiogroup" aria-label="Split">${SPLITS.map(([id, , , , d]) => `<label class="choice"><input type="radio" name="split" value="${id}" data-in="split" ${OB.split === id ? "checked" : ""}><span><b>${id === "custom" ? "Custom" : id}</b><small>${d}</small></span><span></span></label>`).join("")}</div>
    ${OB.split === "custom" ? `<div class="pane" style="gap:6px">
      <label class="slider"><span>Needs</span><input type="range" min="20" max="80" step="5" value="${n}" data-in="needs"><b>${n}%</b></label>
      <label class="slider"><span>Wants</span><input type="range" min="0" max="${100 - n}" step="5" value="${w}" data-in="wants"><b>${w}%</b></label>
      <div class="slider"><span>Save</span><span class="faint">What's left</span><b>${s}%</b></div></div>` : ""}`;
  },
  goal: () => `<span class="badge">${icon("flag", 26)}</span>
    <h1>What are you saving for first?</h1>
    <p class="lede">We'll make it your first goal and point your savings at it. You can add more under Plan → Goals.</p>
    <div class="chips" role="group" aria-label="First goal">${GOALS.map(([id, t, ic]) => `<button class="chip" data-act="goal" data-id="${id}" aria-pressed="${OB.goal === id}">${icon(ic, 16)}${t}</button>`).join("")}</div>`,
  done: () => `<span class="badge" style="background:var(--good-soft);color:var(--good)">${icon("check", 26)}</span>
    <h1>You're all set</h1>
    <p class="lede">${OB.mode === "sample" ? "Next, a quick tour of where things are. Switch to your own budget from Settings whenever you like." : "Next, a 20-second tour of where things are. Here are two last settings."}</p>
    ${OB.mode === "sample" ? "" : `<label class="line"><span>Update investment prices automatically<small>Only ticker symbols are sent, never amounts.</small></span><input class="switch" type="checkbox" data-in="prices" ${OB.prices ? "checked" : ""}></label>
    <label class="line"><span>Currency</span><select class="inp" style="height:34px;font-size:14px" data-in="currency">${["USD", "EUR", "GBP", "CAD", "AUD"].map((c) => `<option ${c === OB.currency ? "selected" : ""}>${c}</option>`).join("")}</select></label>`}`,
};
const hint = (t) => `<p class="hint">${t}</p>`;
const FOOT = {
  welcome: () => `<button class="btn primary big" data-act="next">${OB.mode === "sample" ? "Take a look around" : "Let's set it up"}</button>${hint(narrow() ? "Swipe or tap to continue" : "Press Enter to continue")}`,
  unlock: () => OB.bio ? `<button class="btn primary big" data-act="next">Next</button>` : `<button class="btn primary big" data-act="bio" ${OB.busy ? "disabled" : ""}>${OB.busy ? "Waiting for " + bioName() + "…" : "Turn on " + bioName()}</button><button class="btn plain" data-act="next">Not now</button>`,
  about: () => `<button class="btn primary big" data-act="about">Next</button><button class="btn plain" data-act="next">Skip for now</button>`,
  connect: () => { const ok = OB.conn.via === "hand" || OB.conn.st === "done"; return `<button class="btn primary big" data-act="next" ${ok ? "" : "disabled"}>Next</button>${ok ? "" : '<button class="btn plain" data-act="next">Skip for now</button>'}`; },
  split: () => `<button class="btn primary big" data-act="next">Use ${OB.split === "custom" ? mix().join("/") : OB.split}</button>`,
  goal: () => `<button class="btn primary big" data-act="next">${OB.goal === "none" ? "Skip goals for now" : "Next"}</button>`,
  done: () => `<button class="btn primary big" data-act="next">Start the tour</button><button class="btn plain" data-act="skiptour">Skip the tour</button>`,
};

// right-hand pictures
const ring = (pct, size = 220, col = "var(--accent)", inner = "") => `<div class="ring-wrap" style="width:${size}px;height:${size}px"><svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="42" fill="none" stroke="var(--track)" stroke-width="9"/><circle class="arc" cx="50" cy="50" r="42" fill="none" stroke="${col}" stroke-width="9" stroke-linecap="round" pathLength="100" stroke-dasharray="100" stroke-dashoffset="100" data-arc="${pct}"/></svg><div class="ring-mid">${inner}</div></div>`;
const PIC = {
  welcome: () => `<div style="position:relative">
    <svg class="hero-svg" viewBox="0 0 400 300"><defs><clipPath id="jar"><rect x="40" y="30" width="320" height="240" rx="28"/></clipPath>
      <linearGradient id="liq" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2ed3a0"/><stop offset="1" stop-color="#14a37c"/></linearGradient></defs>
      <rect x="40" y="30" width="320" height="240" rx="28" fill="var(--card)"/>
      <g clip-path="url(#jar)">
        <rect class="bar-r" x="112" y="140" width="44" height="90" rx="8" fill="var(--accent)" style="transform-box:fill-box;transform-origin:bottom;animation:grow 800ms var(--ease-spring) both"/>
        <rect class="bar-r" x="178" y="100" width="44" height="130" rx="8" fill="var(--accent)" style="transform-box:fill-box;transform-origin:bottom;animation:grow 800ms 120ms var(--ease-spring) both"/>
        <rect class="bar-r" x="244" y="64" width="44" height="166" rx="8" fill="var(--accent)" style="transform-box:fill-box;transform-origin:bottom;animation:grow 800ms 240ms var(--ease-spring) both"/>
        <path class="wave b" d="M0 222q50-18 100 0t100 0 100 0 100 0 100 0 100 0V300H0z" fill="#2ed3a0"/>
        <path class="wave" d="M0 230q50-16 100 0t100 0 100 0 100 0 100 0 100 0V300H0z" fill="url(#liq)"/>
      </g></svg>
    <div class="floaty" style="left:-4%;top:12%;animation-delay:0s, 300ms"><i class="dot" style="background:var(--good)"></i>Paycheck <b class="money">+$2,840</b></div>
    <div class="floaty" style="right:-2%;top:40%;animation-delay:-2s, 500ms"><i class="dot" style="background:var(--s1)"></i>Rent paid <b class="money">$1,540</b></div>
    <div class="floaty" style="left:8%;bottom:4%;animation-delay:-4s, 700ms"><i class="dot" style="background:var(--s3)"></i>Saved this month <b class="money">$350</b></div></div>`,
  unlock: () => `<div class="scan ${OB.busy ? "busy" : OB.bio ? "ok" : ""}">${OB.bio
      ? `<svg width="96" height="96" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"><circle class="ring-ok" pathLength="1" cx="10" cy="10" r="8"/><path class="ring-ok" pathLength="1" d="M6.2 10.4 8.8 13l5-5.6" style="animation-delay:.25s"/></svg>`
      : icon(S.device === "phone" ? "face" : "fingerprint", 96)}</div>
    <p class="muted" style="text-align:center">${OB.bio ? `${bioName()} is on` : OB.busy ? (S.device === "phone" ? "Look at your phone…" : "Touch the sensor…") : "Faster unlocks, same encryption"}</p>`,
  about: () => {
    const [rent, median] = place(), inc = income(), age = +OB.about.age || 0, stocks = Math.max(30, Math.min(95, 110 - (age || 30)));
    const city = OB.about.city || PLACES[OB.about.state].name, diff = inc ? Math.round(((inc - median) / median) * 100) : 0;
    return `<p class="faint" style="text-align:center">What your answers unlock (made-up local figures)</p>
    <div class="preview">
      <div class="pv ${inc ? "" : "off"}"><span class="pi">${icon("chart")}</span><span><small>Salary check</small>${inc ? `<b class="money">${money(inc)}</b> <small style="display:inline">is ${Math.abs(diff)}% ${diff >= 0 ? "above" : "below"} the ${esc(city)} median</small>` : "<b>Add your income to compare</b>"}
        <div class="meter"><i data-w="${Math.min(100, (inc / (median * 2)) * 100)}" style="width:0;background:${diff >= 0 ? "var(--good)" : "var(--warn)"}"></i><u data-left="50" style="left:0"></u></div></span></div>
      <div class="pv"><span class="pi">${icon("house")}</span><span><small>Local prices</small><b class="money" data-count="${rent}">$0</b> <small style="display:inline">a month for a 1-bed in ${esc(city)}</small></span></div>
      <div class="pv ${age ? "" : "off"}"><span class="pi">${icon("trend")}</span><span><small>Investing mix for your age</small><b>${stocks}% stocks · ${100 - stocks}% bonds</b>
        <div class="meter"><i data-w="${stocks}" style="width:0;background:var(--s1)"></i></div></span></div>
    </div>`;
  },
  connect: () => {
    const c = OB.conn, done = c.st === "done";
    const first = c.via === "file" ? "import" : c.via === "hand" ? "edit" : "bank";
    return `<div class="pipe ${c.st === "busy" ? "busy" : ""}"><span class="node">${icon(first, 28)}</span><span class="lane"><i></i><i></i><i></i></span><span class="node">${icon("lock", 28)}</span><span class="lane"><i></i><i></i><i></i></span><span class="node" style="${done ? "color:var(--good)" : ""}">${icon(done ? "check" : "device", 28)}</span></div>
    <div class="pipe-cap"><span>${c.via === "file" ? "Your file" : c.via === "hand" ? "You" : "Your bank"}</span><span></span><span>Encrypted</span><span></span><span>This device</span></div>
    ${done ? [["Everyday Checking", "Northwind Bank", 1810.49], ["High-Yield Savings", "Northwind Bank", 17852.96], ["Rewards Card", "Lakeside Credit Union", -1865.19]].map(([n, b, v], k) =>
      `<div class="acct" style="animation-delay:${k * 140}ms"><span class="pi">${icon(v < 0 ? "card" : "bank")}</span><span><b>${n}</b><small class="faint" style="display:block">${b}</small></span><b class="money" data-count="${v}" data-dp="2">$0.00</b></div>`).join("") :
      `<p class="muted" style="text-align:center">${c.st === "busy" ? "Pulling balances and 90 days of transactions…" : c.st === "error" ? "Nothing was saved. Try a new token." : "Read-only access. FluidBudgeting can never move money."}</p>`}`;
  },
  split: () => {
    const m = mix(), th = takeHome(), names = ["Needs", "Wants", "Save"], cols = ["var(--s1)", "var(--s2)", "var(--s3)"], what = ["Rent, bills, groceries", "Eating out, fun, shopping", "Goals, investing, emergency fund"];
    return `<p class="muted" style="text-align:center">Your take-home is about <b class="money" data-count="${th}">${money(th)}</b> a month</p>
    <div class="split-bar">${m.map((p, k) => `<div data-grow="${Math.max(p, 0.001)}" style="background:${cols[k]}">${p >= 12 ? p + "%" : ""}</div>`).join("")}</div>
    <div class="preview">${m.map((p, k) => `<div class="pv" style="grid-template-columns:12px 1fr auto;padding:12px 14px"><i style="width:12px;height:12px;border-radius:4px;background:${cols[k]}"></i><span><b style="font-size:15px">${names[k]}</b><small>${what[k]}</small></span><b class="money" data-count="${Math.round((th * p) / 100)}" data-v="${Math.round((th * p) / 100)}">${money(Math.round((th * p) / 100))}</b></div>`).join("")}</div>`;
  },
  goal: () => {
    if (OB.goal === "none") return `${ring(0, 200, "var(--track)", `<b style="color:var(--text-3)">No goal yet</b>`)}<p class="muted" style="text-align:center">Add goals any time under Plan → Goals.</p>`;
    const save = Math.round((takeHome() * mix()[2]) / 100) || 50, needs = Math.round((takeHome() * mix()[0]) / 100);
    const target = { emergency: needs * 3, card: 1865, house: 40000, trip: 3000, retire: 7000 }[OB.goal];
    const months = Math.max(1, Math.ceil(target / save)), when = new Date(2026, 11 + months, 1).toLocaleDateString("en-US", { month: "short", year: "numeric" });
    const name = GOALS.find((g) => g[0] === OB.goal)[1];
    return `${ring(Math.min(100, (12 / months) * 100), 200, "var(--s3)", `<b>${months} ${months === 1 ? "month" : "months"}</b><small class="faint">to ${money(target)}</small>`)}
    <p class="muted" style="text-align:center"><b>${name}</b>: saving <b class="money">${money(save)}</b> a month gets you there by <b>${when}</b>. The ring shows how much of it one year covers.</p>`;
  },
  done: () => {
    const chips = OB.mode === "sample" ? ["Sample data loaded", "Switch to yours in Settings"] : [OB.bio && bioName() + " on", OB.conn.st === "done" ? (OB.conn.via === "file" ? "214 transactions imported" : "3 accounts connected") : OB.conn.via === "hand" ? "Adding by hand" : null, (OB.split === "custom" ? mix().join("/") : OB.split) + " split", OB.goal !== "none" && GOALS.find((g) => g[0] === OB.goal)[1] + " goal", (OB.about.city || PLACES[OB.about.state].name) + ", " + OB.about.state].filter(Boolean);
    return `<svg class="done-check" width="140" height="140" viewBox="0 0 100 100" style="margin:0 auto;display:block"><circle cx="50" cy="50" r="44" fill="var(--good-soft)"/><path d="M30 52 44 66 71 36" pathLength="1" fill="none" stroke="var(--good)" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/></svg>
    <div class="summary">${chips.map((c, k) => `<span style="animation-delay:${400 + k * 90}ms">${icon("check", 14)}${esc(c)}</span>`).join("")}</div>`;
  },
};

// ---------- app shell (Home) ----------
const PER = {
  month: { label: "vs last month", net: 137771, netD: -1710, spent: 2176, spentD: -5.1, pending: 142, card: 25, cats: [["Housing", 1540], ["Groceries", 312], ["Dining", 186], ["Transport", 84], ["Utilities", 54]], seed: 3 },
  d30: { label: "30 days", net: 137771, netD: 2240, spent: 3410, spentD: 2.4, pending: 142, card: 25, cats: [["Housing", 1540], ["Groceries", 702], ["Dining", 488], ["Transport", 410], ["Utilities", 270]], seed: 7 },
  m3: { label: "3 months", net: 137771, netD: 6930, spent: 10280, spentD: -3.8, pending: 142, card: 25, cats: [["Housing", 4620], ["Groceries", 2088], ["Dining", 1390], ["Transport", 1302], ["Utilities", 880]], seed: 11 },
  year: { label: "This year", net: 137771, netD: 21410, spent: 39550, spentD: 4.2, pending: 142, card: 25, cats: [["Housing", 18480], ["Groceries", 8020], ["Dining", 5470], ["Transport", 4680], ["Utilities", 2900]], seed: 19 },
};
const CATCOL = ["var(--s1)", "var(--s3)", "var(--s2)", "#9b7be6", "#e0b43d"];
const BUDGETS = [["Groceries", 312, 500], ["Dining out", 186, 150], ["Transport", 84, 200], ["Fun", 90, 120]];
const TX = [["cart", "Corner Market", "Groceries · Today", -54.21], ["bolt", "Lakeside Utilities", "Utilities · Yesterday", -84.1], ["piggy", "Paycheck · Acme Co", "Income · Dec 1", 2840], ["cup", "Bean & Leaf Café", "Dining · Nov 30", -6.75], ["bus", "Metro Transit", "Transport · Nov 30", -2.9]];
const NEWTX = [["cart", "Green Basket Grocery", "Groceries · Just now", -38.12], ["bus", "City Parking", "Transport · Just now", -12], ["play", "Streamly", "Subscription · Just now", -11.99]];
const GOAL = { name: "Emergency fund", target: 13140 };
function sparkPath(seed, w = 300, h = 110) {
  let v = 50, pts = [];
  for (let i = 0; i < 30; i++) { v += Math.sin(i * 0.7 + seed) * 6 + Math.cos(i * 1.3 * seed) * 3 + 1.1; pts.push(v); }
  const lo = Math.min(...pts), hi = Math.max(...pts);
  const xy = pts.map((p, i) => [(i / 29) * w, h - 8 - ((p - lo) / (hi - lo || 1)) * (h - 20)]);
  const d = xy.map(([x, y], i) => (i ? "L" : "M") + x.toFixed(1) + " " + y.toFixed(1)).join("");
  return [d, d + `L${w} ${h}L0 ${h}Z`, xy[29]];
}
const ILL = {
  receipt: `<svg class="ill" viewBox="0 0 120 84" aria-hidden="true"><ellipse cx="60" cy="78" rx="40" ry="5" fill="var(--track)"/><path d="M38 10h44v62l-5-4-6 4-6-4-6 4-6-4-6 4-5-4-4 4z" fill="var(--card)" stroke="var(--line-strong)"/><path d="M46 24h28M46 34h20M46 44h24" stroke="var(--s1)" stroke-width="3" stroke-linecap="round" opacity=".6"/><circle cx="88" cy="22" r="10" fill="var(--accent-soft)"/><path d="M88 17v10M83 22h10" stroke="var(--accent)" stroke-width="2.4" stroke-linecap="round"/></svg>`,
  chart: `<svg class="ill" viewBox="0 0 120 84" aria-hidden="true"><ellipse cx="60" cy="78" rx="44" ry="5" fill="var(--track)"/><rect x="18" y="12" width="84" height="58" rx="10" fill="var(--card)" stroke="var(--line-strong)"/><path d="M28 56c10-2 14-14 24-16s14 6 22 2 12-14 18-18" fill="none" stroke="var(--s3)" stroke-width="3" stroke-linecap="round" stroke-dasharray="4 5"/></svg>`,
  target: `<svg class="ill" viewBox="0 0 120 84" aria-hidden="true"><ellipse cx="60" cy="78" rx="34" ry="5" fill="var(--track)"/><circle cx="60" cy="40" r="30" fill="var(--card)" stroke="var(--line-strong)"/><circle cx="60" cy="40" r="19" fill="none" stroke="var(--s2)" stroke-width="3" opacity=".5"/><circle cx="60" cy="40" r="7" fill="var(--s2)"/><path d="M60 40 88 14M82 12l6 2 2 6" stroke="var(--text-2)" stroke-width="2.4" stroke-linecap="round" fill="none"/></svg>`,
  cards: `<svg class="ill" viewBox="0 0 120 84" aria-hidden="true"><ellipse cx="60" cy="78" rx="42" ry="5" fill="var(--track)"/><rect x="26" y="20" width="60" height="38" rx="7" fill="var(--s3)" opacity=".35" transform="rotate(-8 56 39)"/><rect x="34" y="26" width="60" height="38" rx="7" fill="var(--card)" stroke="var(--line-strong)"/><rect x="34" y="34" width="60" height="7" fill="var(--s1)" opacity=".5"/><path d="M42 54h14" stroke="var(--text-3)" stroke-width="3" stroke-linecap="round"/></svg>`,
};
const emptyBox = (ill, t, d, btn) => `<div class="empty">${ILL[ill]}<b>${t}</b><span style="font-size:13px">${d}</span>${btn ? `<button class="btn small primary" data-act="nop">${btn}</button>` : ""}</div>`;
const skel = (h, w = "100%") => `<div class="skel" style="height:${h}px;width:${w}"></div>`;

function renderApp() {
  const navHtml = NAV.map(([id, ic, t]) => `<button class="nav" data-act="nav" data-id="${id}" id="nav-${id}" ${H.view === id ? 'aria-current="page"' : ""}>${icon(ic)}${t}</button>`).join("");
  screen.innerHTML = `<div class="app">
    <nav class="side" aria-label="Sections"><span class="brand"><svg width="20" height="20" viewBox="0 0 40 40" aria-hidden="true"><rect width="40" height="40" rx="10" fill="#1769e0"/><rect x="11" y="16" width="5" height="12" rx="2" fill="#fff"/><rect x="18" y="12" width="5" height="16" rx="2" fill="#fff"/><rect x="25" y="8" width="5" height="20" rx="2" fill="#fff"/><path d="M4 30c6-4 12 2 18-1s10-4 14-2v13H4z" fill="#2ed3a0"/></svg>FluidBudgeting</span>
      <span class="nav-pill" id="nav-pill"></span>${navHtml}<button class="nav" data-act="nav" data-id="settings" id="nav-settings">${icon("settings")}Settings</button></nav>
    <main class="main" id="main"></main>
    <nav class="tabbar" aria-label="Sections">${NAV.map(([id, ic, t]) => `<button data-act="nav" data-id="${id}" id="tab-${id}" ${H.view === id ? 'aria-current="page"' : ""}>${icon(ic, 22)}${t}</button>`).join("")}</nav>
  </div>`;
  renderMain();
}
function movePill() { const on = $(`#nav-${H.view}`, screen), pill = $("#nav-pill", screen); if (on && pill) pill.style.top = on.offsetTop + "px"; }
function renderMain() {
  const main = $("#main", screen); if (!main) return;
  movePill();
  for (const b of $$("[data-act=nav]", screen)) b.dataset.id === H.view ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current");
  if (H.view !== "home") {
    const n = NAV.find((x) => x[0] === H.view) || ["settings", "settings", "Settings", "Security, sync, backups and appearance."];
    main.innerHTML = `<div class="in"><div class="head"><h1>${n[2]}</h1></div><div class="card">${emptyBox("cards", n[2] + " isn't part of this mockup", n[3], "")}<p style="text-align:center"><button class="btn" data-act="nav" data-id="home">Back to Home</button></p></div></div>`;
    return;
  }
  const p = PER[H.period], st = H.state;
  const head = `<div class="head"><h1>Home</h1><div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
      <div class="seg" id="period" role="group" aria-label="Compare with">${Object.entries(PER).map(([k, v]) => `<button data-act="period" data-id="${k}" aria-pressed="${H.period === k}">${v.label}</button>`).join("")}</div>
      <button class="btn small" data-act="sync" id="sync-btn" aria-label="Sync now">${icon("sync", 15)}<span>Sync</span></button></div></div>`;
  if (st === "loading") {
    main.innerHTML = head + `<div class="stats">${[0, 1, 2, 3].map(() => `<div class="card stat" style="display:grid;gap:8px">${skel(10, "50%")}${skel(22, "70%")}${skel(10, "40%")}</div>`).join("")}</div>
      <div class="cards">${[0, 1, 2, 3].map(() => `<div class="card" style="display:grid;gap:10px">${skel(10, "30%")}${skel(22)}${skel(90)}</div>`).join("")}</div>`;
    $$(".seg", main).forEach(placePill);
    return;
  }
  const empty = st === "empty", total = p.cats.reduce((a, c) => a + c[1], 0);
  const statCard = (label, val, delta, opts = "") => `<div class="card stat"><small>${label}</small><b class="money" ${empty ? "" : `data-count="${val}" ${opts}`}>${empty ? "—" : "$0"}</b><span class="d">${empty ? `<span class="faint">Nothing yet</span>` : delta}</span></div>`;
  const dl = (v, suffix, good) => `<span style="color:${good ? "var(--good)" : "var(--bad)"}">${v < 0 ? "▼" : "▲"} ${suffix}</span>`;
  const [line, area, last] = sparkPath(p.seed);
  const g = Math.min(100, (H.goal / GOAL.target) * 100);
  const txs = [...(H.synced ? NEWTX.map((t) => [...t, "new"]) : []), ...TX];
  main.innerHTML = (st === "error" ? `<div class="banner" role="alert">${icon("warn")}<span><b>Couldn't refresh from Northwind Bank.</b> Your data on this device is fine. We'll try again in 4 hours.</span><button class="btn small" data-act="retry">Try again</button></div>` : "") + head +
    `<div class="stats in">${statCard("Net worth", p.net, dl(p.netD, money(Math.abs(p.netD)) + " " + (H.period === "month" ? "this week" : p.label.toLowerCase()), p.netD > 0))}
      ${statCard("Spent", p.spent, dl(p.spentD, Math.abs(p.spentD) + "%", p.spentD < 0))}
      ${statCard("Still pending", p.pending, `<span class="faint">3 charges</span>`)}
      <div class="card stat"><small>Card use</small><b ${empty ? "" : `data-count="${p.card}" data-fmt="pct"`}>${empty ? "—" : "0%"}</b><div class="meter" style="margin-top:4px"><i data-w="${empty ? 0 : p.card}" style="width:0;background:var(--good)"></i></div></div></div>
    <div class="cards in">
      <section class="card"><div class="ch"><h3>Spending · ${p.label}</h3><button class="btn plain small">Go deeper ${icon("chevron", 14)}</button></div>
        ${empty ? emptyBox("receipt", "No spending yet", "Connect a bank or import a file and this fills itself in.", "Connect a bank") : `
        <div class="sbar" role="img" aria-label="Spending by category">${p.cats.map(([n, v], k) => `<i data-w="${(v / total) * 100}" style="background:${CATCOL[k]}" title="${n} ${money(v)}"></i>`).join("")}</div>
        <div class="cats">${p.cats.map(([n, v], k) => `<div class="cat"><i style="background:${CATCOL[k]}"></i><span>${n}</span><b class="money" data-count="${v}" data-v="${H.prev?.[n] ?? 0}">$0</b></div>`).join("")}</div>`}</section>
      <section class="card"><div class="ch"><h3>Net worth</h3><span class="faint">${p.label}</span></div>
        ${empty ? emptyBox("chart", "Add an account", "Your net worth over time shows up here.", "") : `
        <svg class="spark" viewBox="0 0 300 110" preserveAspectRatio="none" aria-label="Net worth trend, rising"><defs><linearGradient id="ar" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--s1)" stop-opacity=".25"/><stop offset="1" stop-color="var(--s1)" stop-opacity="0"/></linearGradient></defs>
          <path class="ar" d="${area}" fill="url(#ar)"/><path class="ln" d="${line}" pathLength="1" fill="none" stroke="var(--s1)" stroke-width="2.2" vector-effect="non-scaling-stroke"/><circle class="ar" cx="${last[0]}" cy="${last[1]}" r="4" fill="var(--s1)"/></svg>`}</section>
      <section class="card"><div class="ch"><h3>Budgets this month</h3></div>
        ${empty ? emptyBox("cards", "Budgets come from your split", "Your 50/30/20 split fills these in once money comes in.", "") : BUDGETS.map(([n, v, cap]) => `<div class="budget ${v > cap ? "over" : ""}"><div class="row"><span>${n}</span><span class="money ${v > cap ? "" : "muted"}" style="${v > cap ? "color:var(--bad)" : ""}">${money(v)} of ${money(cap)}</span></div><div class="bt"><i data-w="${Math.min(100, (v / cap) * 100)}"></i></div></div>`).join("")}</section>
      <section class="card"><div class="ch"><h3>Goal</h3></div>
        ${empty ? emptyBox("target", "No goals yet", "Pick something to save for.", "Add a goal") : `<div class="goal" id="goal">${ring(g, 96, "var(--s3)", `<b>${Math.floor(g)}%</b>`)}<div style="display:grid;gap:6px"><b>${GOAL.name}</b><span class="muted"><span class="money" data-count="${H.goal}" data-v="${H.goalPrev ?? 0}">$0</span> of ${money(GOAL.target)}</span><button class="btn small" data-act="addgoal" style="justify-self:start">${icon("plus", 14)} Add $300</button></div></div>`}</section>
      <section class="card span2"><div class="ch"><h3>Recent activity</h3><span class="faint">${H.synced ? "Synced just now" : "Synced 2 hours ago"}</span></div>
        ${empty ? emptyBox("receipt", "Nothing here yet", "Transactions appear here as soon as a bank syncs or a file is imported.", "") : txs.map(([ic, n, sub, v, isNew], k) => `<button class="tx ${isNew ? "new" : ""}" data-act="tx" data-k="${k}" style="${isNew ? `animation-delay:${k * 120}ms` : ""}"><span class="ti">${icon(ic, 16)}</span><span><b style="font-weight:550">${n}</b><small>${sub}</small></span><b class="money" style="${v > 0 ? "color:var(--good)" : ""}">${v > 0 ? "+" : ""}${money(v, 2)}</b></button>`).join("")}</section>
    </div>`;
  $$(".seg", main).forEach(placePill);
  growIn(main); countUps(main);
  H.prev = Object.fromEntries(p.cats); H.goalPrev = H.goal;
}
function openSheet(k) {
  const txs = [...(H.synced ? NEWTX : []), ...TX], [ic, n, sub, v] = txs[k];
  const sc = document.createElement("div"); sc.className = "sheet-scrim"; sc.dataset.act = "closesheet";
  const sh = document.createElement("div"); sh.className = "sheet"; sh.setAttribute("role", "dialog"); sh.setAttribute("aria-modal", "true"); sh.setAttribute("aria-label", n);
  sh.innerHTML = `<div style="display:flex;justify-content:space-between;align-items:center"><span class="ti" style="display:grid;place-items:center;width:40px;height:40px;border-radius:11px;background:var(--track)">${icon(ic, 20)}</span><button class="btn plain" data-act="closesheet" aria-label="Close">${icon("close")}</button></div>
    <div><p class="muted">${n}</p><p class="amt money" style="${v > 0 ? "color:var(--good)" : ""}">${v > 0 ? "+" : ""}${money(v, 2)}</p><p class="faint">${sub}</p></div>
    <div class="card" style="padding:12px;display:grid;gap:8px"><div class="line"><span>Category</span><b>${sub.split(" · ")[0]}</b></div><div class="line"><span>Account</span><b>Everyday Checking</b></div><div class="line"><span>Every payment to this store</span><input class="switch" type="checkbox" checked aria-label="Apply to every payment"></div></div>
    <button class="btn" data-act="closesheet">Done</button>`;
  screen.append(sc, sh); $("button", sh).focus();
}
function closeSheet() { const sh = $(".sheet", screen), sc = $(".sheet-scrim", screen); if (!sh) return; sh.classList.add("out"); sc.style.opacity = 0; sc.style.transition = "opacity .2s"; setTimeout(() => { sh.remove(); sc.remove(); }, reduced() ? 0 : 230); }

// ---------- guided tour on the real app ----------
const TOUR = () => [...NAV.map(([id, , t, d]) => [narrow() ? "tab-" + id : "nav-" + id, t, d]), ["sync-btn", "Always up to date", "Banks refresh every 4 hours and when you open the app. Tap Sync to do it now."]];
function startTour() {
  const spot = document.createElement("div"); spot.className = "spot"; spot.id = "spot";
  const coach = document.createElement("div"); coach.className = "coach"; coach.id = "coach"; coach.setAttribute("role", "dialog"); coach.setAttribute("aria-live", "polite");
  screen.append(spot, coach); placeTour();
}
function placeTour() {
  const spot = $("#spot", screen), coach = $("#coach", screen); if (!spot) return;
  const list = TOUR(), [id, t, d] = list[OB.tour], el = $("#" + id, screen); if (!el) return;
  coach.innerHTML = `<h3>${t}</h3><p class="muted" style="font-size:13.5px">${d}</p><div class="row"><span class="dots">${list.map((_, k) => `<i class="${k === OB.tour ? "on" : ""}"></i>`).join("")}</span>
    <span style="display:flex;gap:6px">${OB.tour ? `<button class="btn small" data-act="tourback">Back</button>` : `<button class="btn small plain" data-act="tourend">Skip</button>`}<button class="btn small primary" data-act="tournext">${OB.tour === list.length - 1 ? "Done" : "Next"}</button></span></div>`;
  const r = el.getBoundingClientRect(), s = screen.getBoundingClientRect();
  const x = r.left - s.left, y = r.top - s.top;
  Object.assign(spot.style, { left: x - 4 + "px", top: y - 4 + "px", width: r.width + 8 + "px", height: r.height + 8 + "px" });
  const cw = coach.offsetWidth, ch = coach.offsetHeight, W = s.width, Hh = s.height;
  let cx, cy;
  if (!narrow() && x < 220) { cx = x + r.width + 18; cy = Math.max(10, Math.min(Hh - ch - 10, y - 10)); }
  else { cx = Math.max(14, Math.min(W - cw - 14, x + r.width / 2 - cw / 2)); cy = y + r.height + 14 + ch < Hh ? y + r.height + 14 : y - ch - 14; }
  coach.style.left = cx + "px"; coach.style.top = cy + "px";
  $(".btn.primary", coach).focus({ preventScroll: true });
}
function endTour() { $("#spot", screen)?.remove(); $("#coach", screen)?.remove(); OB.phase = "app"; toast("Welcome aboard. Replay the intro any time in Settings."); notesOnboarding(); }

// ---------- events ----------
const ACT = {
  showpass() { OB.show = !OB.show; renderVault(); $("#pass", screen).focus(); },
  next() { go(1); }, back() { go(-1); },
  skipall() { epoch++; OB.phase = "app"; render(); toast("Skipped. Replay the intro any time in Settings.", "info"); },
  skiptour() { epoch++; OB.phase = "app"; render(); toast("You're in. Replay the tour any time in Settings."); },
  bio() { OB.busy = true; renderWizard(); later(() => { OB.busy = false; OB.bio = true; renderWizard(); later(() => steps()[OB.i] === "unlock" && go(1), 1100); }, 1300); },
  about() {
    const age = +OB.about.age;
    OB.aboutErr = OB.about.age && (age < 14 || age > 110 || !Number.isInteger(age)) ? { age: "Enter an age from 14 to 110." } : {};
    if (OB.aboutErr.age) { OB.dir = ""; renderWizard(); const f = $(".field.err", screen); f.classList.add("shake"); $("input", f).focus(); return; }
    go(1);
  },
  goal(b) { OB.goal = b.dataset.id; $$(".chip", screen).forEach((c) => c.setAttribute("aria-pressed", c === b)); $(".ob-foot", screen).innerHTML = FOOT.goal(); updatePic(); },
  nav(b) {
    if (OB.phase === "tour" && S.tab === "onboarding") return;
    H.view = b.dataset.id; renderMain();
    if (narrow()) $$(".tabbar button", screen).forEach((t) => (t.dataset.id === H.view ? t.setAttribute("aria-current", "page") : t.removeAttribute("aria-current")));
  },
  period(b) { H.period = b.dataset.id; renderMain(); },
  sync(b) {
    if (H.state !== "loaded" || b.disabled) return;
    b.disabled = true; $("svg", b).classList.add("spin"); $("span", b).textContent = "Syncing";
    later(() => { H.synced = true; renderMain(); toast(`${NEWTX.length} new transactions from Northwind Bank`, "sync"); }, 1400);
  },
  retry(b) { b.innerHTML = icon("sync", 14, "spin") + " Trying"; b.disabled = true; later(() => { H.state = "loaded"; renderMain(); notesMotion(); toast("Refreshed. Everything's up to date."); }, 1200); },
  addgoal(b) {
    const before = H.goal / GOAL.target; H.goal = Math.min(GOAL.target, H.goal + 300);
    const after = H.goal / GOAL.target;
    renderMain();
    const crossed = [0.5, 0.75, 1].find((m) => before < m && after >= m);
    if (crossed) later(() => { const r = $("#goal .ring-wrap", screen).getBoundingClientRect(), s = screen.getBoundingClientRect(); confetti(r.left - s.left + r.width / 2, r.top - s.top + r.height / 2); toast(crossed === 1 ? "Goal reached!" : `${crossed * 100}% of the way to your emergency fund`, "flag"); }, 600);
  },
  tx(b) { openSheet(+b.dataset.k); }, closesheet: closeSheet,
  tournext() { if (OB.tour >= TOUR().length - 1) return endTour(); OB.tour++; placeTour(); },
  tourback() { OB.tour = Math.max(0, OB.tour - 1); placeTour(); }, tourend: endTour,
  state(b) { H.state = b.dataset.id; H.synced = false; renderMain(); notesMotion(); if (H.state === "loading") later(() => { if (H.state !== "loading") return; H.state = "loaded"; renderMain(); notesMotion(); }, 1800); },
  replay(b) {
    const w = b.dataset.id;
    if (w === "load") return ACT.state({ dataset: { id: "loading" } });
    if (S.tab !== "motion") return;
    if (w === "sync") { H.state = "loaded"; H.synced = false; renderMain(); later(() => ACT.sync($("#sync-btn", screen)), 200); }
    if (w === "period") { const ks = Object.keys(PER); ACT.period({ dataset: { id: ks[(ks.indexOf(H.period) + 1) % ks.length] } }); }
    if (w === "goal") { H.state = "loaded"; H.goal = 6280; renderMain(); later(() => ACT.addgoal(), 400); }
    if (w === "sheet") { H.state = "loaded"; renderMain(); openSheet(0); }
    if (w === "error") ACT.state({ dataset: { id: "error" } });
    if (w === "empty") ACT.state({ dataset: { id: "empty" } });
    if (w === "toast") toast("Saved. Your split is now 60/20/20.");
    notesMotion();
  },
  nop() { toast("Not part of this mockup", "info"); },
};
screen.addEventListener("click", (e) => { const a = e.target.closest("[data-act]"); if (a && ACT[a.dataset.act]) { e.preventDefault(); ACT[a.dataset.act](a, e); } });
notes.addEventListener("click", (e) => { const a = e.target.closest("[data-act]"); if (a && ACT[a.dataset.act]) ACT[a.dataset.act](a, e); });

screen.addEventListener("input", (e) => {
  const k = e.target.dataset.in; if (!k) return;
  const v = e.target.type === "checkbox" ? e.target.checked : e.target.value;
  if (k === "pass" || k === "pass2") {
    OB[k] = v; OB.vaultErr = "";
    const pos = e.target.selectionStart; renderVault(); const f = $("#" + k, screen); f.focus(); f.setSelectionRange(pos, pos);
  } else if (["state", "city", "age", "household", "children", "income"].includes(k)) {
    OB.about[k] = v;
    if (k === "state") { OB.about.city = Object.keys(PLACES[v].cities)[0]; const sel = $("[data-in=city]", screen); sel.innerHTML = Object.keys(PLACES[v].cities).map((c) => `<option>${esc(c)}</option>`).join("") + `<option value="">Somewhere else in the state</option>`; }
    if (k === "age" && OB.aboutErr.age) { OB.aboutErr = {}; const f = e.target.closest(".field"); f.classList.remove("err"); $(".msg", f).textContent = ""; }
    updatePic();
  } else if (k === "token") {
    OB.conn.token = v; if (OB.conn.st === "error") { OB.conn.st = "idle"; $(".err-box", screen)?.remove(); e.target.classList.remove("err"); }
    $("[data-form=token] .btn", screen).disabled = !v;
  } else if (k === "needs" || k === "wants") {
    let [n, w] = OB.custom; if (k === "needs") { n = +v; w = Math.min(w, 100 - n); } else w = +v;
    OB.custom = [n, w, 100 - n - w];
    const sl = $$(".slider", screen); $("b", sl[0]).textContent = n + "%"; $("b", sl[1]).textContent = w + "%"; $("input", sl[1]).max = 100 - n; $("input", sl[1]).value = w; $("b", sl[2]).textContent = 100 - n - w + "%";
    $(".ob-foot", screen).innerHTML = FOOT.split(); updatePic();
  } else if (k === "prices") OB.prices = v;
});
screen.addEventListener("change", (e) => {
  const k = e.target.dataset.in; if (!k) return;
  const v = e.target.value;
  if (k === "mode") OB.mode = v;
  if (k === "currency") OB.currency = v;
  if (k === "via") { OB.conn.via = v; OB.conn.st = "idle"; renderWizard(); }
  if (k === "split") { OB.split = v; OB.dir = ""; const y = $(".ob-body", screen).scrollTop; renderWizard(); $(".ob-body", screen).scrollTop = y; $$("#pane > *", screen).forEach((x) => (x.style.animation = "none")); $(`[data-in=split][value="${v}"]`, screen).focus(); if (v === "custom") $$(".slider", screen).at(-1).scrollIntoView({ block: "nearest", behavior: reduced() ? "auto" : "smooth" }); }
  if (k === "file" && e.target.files[0]) importFile(e.target.files[0].name);
});
function importFile(name) { OB.conn.file = name; OB.conn.st = "busy"; renderWizard(); later(() => { OB.conn.st = "done"; renderWizard(); }, 1400); }
screen.addEventListener("submit", (e) => {
  e.preventDefault();
  const f = e.target.dataset.form;
  if (f === "vault") {
    if (OB.pass.length < 8) OB.vaultErr = "short"; else if (OB.pass !== OB.pass2) OB.vaultErr = "match";
    if (OB.vaultErr) { renderVault(); $(".vault-in", screen).classList.add("shake"); $(OB.vaultErr === "short" ? "#pass" : "#pass2", screen).focus(); return; }
    OB.busy = true; renderVault();
    later(() => { OB.busy = false; OB.phase = "wizard"; OB.i = 0; OB.dir = "fwd"; render(); }, 1100);
  }
  if (f === "about") ACT.about();
  if (f === "token") {
    OB.conn.st = "busy"; renderWizard();
    later(() => { OB.conn.st = /fail/i.test(OB.conn.token) ? "error" : "done"; renderWizard(); if (OB.conn.st === "error") { const t = $("#token", screen); t.classList.add("shake"); t.focus(); } }, 1600);
  }
});
screen.addEventListener("dragover", (e) => { const d = e.target.closest("[data-drop]"); if (d) { e.preventDefault(); d.classList.add("over"); } });
screen.addEventListener("dragleave", (e) => e.target.closest("[data-drop]")?.classList.remove("over"));
screen.addEventListener("drop", (e) => { const d = e.target.closest("[data-drop]"); if (!d) return; e.preventDefault(); importFile(e.dataTransfer.files[0]?.name || "transactions.csv"); });

document.addEventListener("keydown", (e) => {
  if (S.tab === "onboarding" && OB.phase === "tour") {
    if (e.key === "ArrowRight") { e.preventDefault(); ACT.tournext(); } else if (e.key === "ArrowLeft") { e.preventDefault(); ACT.tourback(); } else if (e.key === "Escape") endTour();
    return;
  }
  if (e.key === "Escape" && $(".sheet", screen)) return closeSheet();
  if (S.tab !== "onboarding" || OB.phase !== "wizard") return;
  if (e.altKey && e.key === "ArrowLeft") { e.preventDefault(); if (OB.i) go(-1); return; }
  const tag = e.target.tagName;
  if (e.key === "Enter" && !["BUTTON", "INPUT", "SELECT", "TEXTAREA"].includes(tag)) { e.preventDefault(); $(".ob-foot .btn.primary:not(:disabled)", screen)?.click(); }
  if (e.key === "Enter" && tag === "INPUT" && e.target.type === "radio") { e.preventDefault(); $(".ob-foot .btn.primary:not(:disabled)", screen)?.click(); }
});
// Swipe on a phone: right goes back, left goes on when the step allows it.
let touch = null;
screen.addEventListener("touchstart", (e) => { if (OB.phase === "wizard" && S.tab === "onboarding" && !e.target.closest("input,select")) touch = [e.touches[0].clientX, e.touches[0].clientY]; }, { passive: true });
screen.addEventListener("touchend", (e) => {
  if (!touch) return; const dx = e.changedTouches[0].clientX - touch[0], dy = e.changedTouches[0].clientY - touch[1]; touch = null;
  if (Math.abs(dx) < 60 || Math.abs(dy) > Math.abs(dx)) return;
  if (dx > 0 && OB.i) go(-1); else if (dx < 0) $(".ob-foot .btn.primary:not(:disabled)", screen)?.click();
});

// ---------- notes beside the mockup ----------
function notesOnboarding() {
  notes.innerHTML = `<h2>Try the new onboarding</h2>
  <ol>
    <li><b>Create the vault.</b> Type a passphrase and watch the strength bar. Try a short one or a mismatch for the errors. Pick <i>Sample data</i> for the short path.</li>
    <li><b>Welcome.</b> The picture builds itself. Press Enter to continue.</li>
    <li><b>${bioName()}.</b> Turn it on and watch the scan, then the check.</li>
    <li><b>About you.</b> Change the city, age and income: the cards on the right update live. Try age 9 for the error.</li>
    <li><b>Bring in your money.</b> Any token connects; type <code>fail</code> for the error. Or drop any file on <i>Import a file</i>.</li>
    <li><b>Split.</b> Arrow keys move between presets; <i>Custom</i> has sliders. The paycheck bar reflows.</li>
    <li><b>First goal</b> (new step). Pick one and see when you'd get there.</li>
    <li><b>Done</b>, then a spotlight tour on the real Home. Arrow keys and Esc work.</li>
  </ol>
  <h3>Everywhere</h3>
  <ul><li>Back button, or Alt+←. On a phone, swipe right to go back, left to go on.</li><li>Skip intro at any time.</li><li>Switch Desktop, Phone, Light, Dark and Reduce motion at the top. <b>Start over</b> resets.</li></ul>
  <h3>What changes from today</h3>
  <ul><li>A full screen with a live picture, instead of a small card over a blurred Home.</li><li>Back button and named steps.</li><li>Connect offers file import and adding by hand, with loading and error states.</li><li>Custom split, and a new first-goal step.</li><li>The tour points at the real app instead of listing sections.</li></ul>
  <p class="faint" style="margin-top:12px">Now on: ${OB.phase === "vault" ? "vault" : OB.phase === "wizard" ? NAMES[steps()[OB.i]] : OB.phase === "tour" ? "tour" : "Home"}.</p>`;
}
function notesMotion() {
  const st = (id, t) => `<button class="btn small" data-act="state" data-id="${id}" style="${H.state === id ? "border-color:var(--accent);color:var(--accent)" : ""}">${t}</button>`;
  const r = (id, t) => `<button class="btn small" data-act="replay" data-id="${id}">${t}</button>`;
  notes.innerHTML = `<h2>Motion and visuals around the app</h2>
  <p class="muted">Home with the proposed motion. Click around, or replay each one.</p>
  <h3>States</h3><div style="display:flex;flex-wrap:wrap;gap:6px">${st("loaded", "Loaded")}${st("loading", "Loading")}${st("empty", "Empty (new vault)")}${st("error", "Sync error")}</div>
  <h3>What moves</h3>
  <table><tbody>
    <tr><td>Load: skeleton shimmer, cards rise in turn, numbers count up</td><td>${r("load", "Replay")}</td></tr>
    <tr><td>Period switch: pill slides, numbers and bars tween</td><td>${r("period", "Next period")}</td></tr>
    <tr><td>Charts draw in; hover a spending colour to lift it</td><td>${r("load", "Replay")}</td></tr>
    <tr><td>Sync: icon spins, new rows slide in highlighted, toast</td><td>${r("sync", "Sync")}</td></tr>
    <tr><td>Budgets fill; over budget turns red and pulses twice</td><td>${r("load", "Replay")}</td></tr>
    <tr><td>Goal milestone at 50%: ring fills, confetti, toast</td><td>${r("goal", "Add $300")}</td></tr>
    <tr><td>Transaction detail: spring panel (bottom sheet on phone)</td><td>${r("sheet", "Open")}</td></tr>
    <tr><td>Empty states get small drawings</td><td>${r("empty", "Show")}</td></tr>
    <tr><td>Errors slide in as a banner with Try again</td><td>${r("error", "Show")}</td></tr>
    <tr><td>Toasts rise from the bottom</td><td>${r("toast", "Show")}</td></tr>
    <tr><td>Sidebar highlight slides; phone tab icon pops</td><td>Click a section</td></tr>
  </tbody></table>
  <h3>Motion tokens</h3>
  <table><tbody><tr><td>Fast: press, hover</td><td>120 ms</td></tr><tr><td>Base: toggles, pills, fades</td><td>220 ms</td></tr><tr><td>Slow: screens, sheets</td><td>420 ms</td></tr><tr><td>Counts and chart draws</td><td>800 ms</td></tr>
  <tr><td>Ease out</td><td><code>.2,.8,.2,1</code></td></tr><tr><td>Spring (SwiftUI: response .4, damping .75)</td><td><code>.3,1.35,.45,1</code></td></tr></tbody></table>
  <p class="faint" style="margin-top:8px">Reduce motion (yours, or the switch at the top) makes everything instant and turns confetti off.</p>`;
}

// ---------- start ----------
if (matchMedia("(prefers-reduced-motion: reduce)").matches) $("#reduce").checked = true, document.body.classList.add("reduce");
route();
}
