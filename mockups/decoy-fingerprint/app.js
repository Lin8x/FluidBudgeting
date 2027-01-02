"use strict";
{
  const REAL = "sunny river boat"; // the made-up passphrase for the made-up budget
  const $ = (s, el = document) => el.querySelector(s);
  const esc = (s) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
  const screen = $("#screen");
  const fp = `<svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" aria-hidden="true"><path d="M6 15.5c.8-1.6 1-3.3 1-5.5a3 3 0 0 1 6 0c0 2 0 4.2-.8 6M4.3 12.5c.4-1 .7-2 .7-3.5a5 5 0 0 1 10 0c0 1.5 0 3-.3 4.5M10 10c0 2.6-.3 4.6-1.4 6.5"/></svg>`;
  const BUDGETS = {
    real: { net: "$84,210", rows: [["Everyday Checking", "$6,180"], ["High-Yield Savings", "$22,400"], ["Roth IRA", "$57,430"], ["Rewards Card", "−$1,800"]] },
    decoy: { net: "$3,940", rows: [["Checking", "$1,120"], ["Savings", "$3,260"], ["Credit Card", "−$440"]] },
  };
  const fresh = () => ({ view: "settings", sheet: null, step: 0, bio: true, on: false, pass: "", opens: "real", source: "real", hidden: [], draft: {}, open: "real", held: false, err: "", show: false, scanned: null, done: {} });
  let st = fresh();

  const TRIES = [
    ["setup", "In Settings, tap Set up decoy and follow the three steps."],
    ["fpReal", "With “My budget” chosen, lock the app and touch the sensor. Your budget opens."],
    ["hold", "Lock again, hold the logo on the lock screen for a second, then touch the sensor. The decoy opens."],
    ["fpDecoy", "Change “Fingerprint opens” to “Always the decoy” and try the sensor again."],
  ];

  TRIES.push(["fix", "Press “Mixed-up fingerprint” below, unlock with the passphrase and pick what the fingerprint should open."]);

  const opt = (id, on, title, text) => `<button class="opt" role="radio" aria-checked="${on}" data-opens="${id}"><i></i><b>${title}</b><span>${text}</span></button>`;
  const choices = (v) => `<div role="radiogroup" aria-label="Fingerprint opens" class="acts">
    ${opt("real", v === "real", "My budget", "To open the decoy, hold the logo on the lock screen for a second, then use your fingerprint.")}
    ${opt("decoy", v === "decoy", "Always the decoy", "Safest if someone could make you unlock it. You type your passphrase to open your budget.")}</div>`;
  const passField = (ph) => `<div class="field"><input id="code" type="${st.show ? "text" : "password"}" autocomplete="off" placeholder="${ph}" aria-label="${ph}" value="${esc(st.draft.pass ?? "")}"><button type="button" data-do="show">${st.show ? "Hide" : "Show"}</button></div>`;

  function settings() {
    return `<div class="page"><div class="top"><h3>Security and privacy</h3></div>
      <section class="card"><h3>App lock</h3>
        <label class="line sw"><span><b>Fingerprint unlock</b><small>Use your fingerprint instead of typing your passphrase.</small></span><input class="switch" type="checkbox" data-do="bio" ${st.bio ? "checked" : ""}></label></section>
      <section class="card"><h3>Decoy mode <span class="pill ${st.on ? "on" : ""}">${st.on ? "On" : "Off"}</span></h3>
        ${st.on
          ? `<div>${st.bio ? `<button class="line" data-sheet="opens"><span><b>Fingerprint opens</b><small>${st.opens === "real" ? "My budget. Hold the logo for the decoy." : "Always the decoy"}</small></span></button>` : ""}
             <button class="line" data-sheet="pass"><span><b>Change decoy passcode</b></span></button>
             <button class="line" data-sheet="data"><span><b>What the decoy shows</b><small>${st.source === "real" ? "Like my budget, with smaller amounts" : "A made-up budget"}</small></span></button></div>
             <button class="btn bare red" data-sheet="off">Turn off decoy</button>`
          : `<p class="muted">Shows a believable fake budget when someone makes you open the app. Works with your passcode and your fingerprint.</p><button class="btn pri" data-do="setup">Set up decoy</button>`}
      </section>
      <div class="home"><button class="btn" data-do="home">Home</button><button class="btn" data-do="lock">Lock the app</button></div></div>`;
  }

  const data = () => `<div role="radiogroup" aria-label="What the decoy shows" class="acts">
      <button class="opt" role="radio" aria-checked="${st.source === "real"}" data-source="real"><i></i><b>Like my budget</b><span>Your usual kinds of spending, with smaller amounts and generic account names.</span></button>
      <button class="opt" role="radio" aria-checked="${st.source === "made"}" data-source="made"><i></i><b>A made-up budget</b><span>Nothing in it comes from you.</span></button></div>
      ${st.source === "real" ? `<details ${st.more ? "open" : ""}><summary>Hide shops from the decoy${st.hidden.length ? ` (${st.hidden.length})` : ""}</summary>${["Northside Clinic", "Lucky Noodle", "Harbor Casino", "Trail Outfitters"].map((v) => `<label><input type="checkbox" data-hide="${v}" ${st.hidden.includes(v) ? "checked" : ""}>${v}</label>`).join("")}</details>` : ""}`;

  function sheet() {
    const err = st.err ? `<p class="err" role="alert">${st.err}</p>` : "";
    const bar = (n) => `<div class="steps" role="img" aria-label="Step ${n} of 3">${[1, 2, 3].map((i) => `<i class="${i <= n ? "on" : ""}"></i>`).join("")}</div>`;
    const wrap = (h) => `<div class="shade"><div class="sheet" role="dialog" aria-modal="true" aria-label="Decoy mode">${h}</div></div>`;
    if (st.sheet === "setup") {
      if (st.step === 1) return wrap(`${bar(1)}<h3>Choose a decoy passcode</h3><p class="muted">Typing this instead of your passphrase opens the decoy. Use 4 or more characters, and don't reuse your passphrase.</p><form class="acts" data-form="code">${passField("Decoy passcode")}${err}<button class="btn pri">Next</button><button type="button" class="btn bare" data-do="close">Cancel</button></form>`);
      if (st.step === 2) return wrap(`${bar(2)}<h3>What should your fingerprint open?</h3>${st.bio ? choices(st.draft.opens) : `<p class="muted">Fingerprint unlock is off, so there's nothing to choose. You can turn it on later and pick then.</p>`}${err}<div class="acts"><button class="btn pri" data-do="finish">${st.bio ? "Confirm with fingerprint" : "Turn on decoy"}</button><button class="btn bare" data-do="back">Back</button></div>`);
      return wrap(`${bar(3)}<h3>Your decoy is ready</h3><div class="card"><p><b>To open the decoy</b><br>${st.bio ? (st.opens === "real" ? "Hold the logo for a second, then use your fingerprint. Or type the decoy passcode." : "Use your fingerprint, or type the decoy passcode.") : "Type the decoy passcode."}</p><p><b>To open your budget</b><br>${st.bio && st.opens === "real" ? "Use your fingerprint or your passphrase." : "Type your passphrase."}</p></div><p class="small">The decoy looks like your budget with smaller amounts. You can change that in Settings.</p><div class="acts"><button class="btn pri" data-do="lock">Lock and try it</button><button class="btn bare" data-do="close">Done</button></div>`);
    }
    if (st.sheet === "fix") return wrap(`<h3>What should your fingerprint open?</h3><p class="muted">You have a decoy, and you haven't chosen this yet. Your fingerprint may be opening the decoy.</p>${choices(st.draft.opens)}${err}<div class="acts"><button class="btn pri" data-do="saveOpens">Confirm with fingerprint</button><button class="btn bare" data-do="close">Not now</button></div>`);
    if (st.sheet === "opens") return wrap(`<h3>Fingerprint opens</h3>${choices(st.draft.opens)}${err}<div class="acts"><button class="btn pri" data-do="saveOpens">Confirm with fingerprint</button><button class="btn bare" data-do="close">Cancel</button></div>`);
    if (st.sheet === "pass") return wrap(`<h3>Change decoy passcode</h3><p class="muted">Your fingerprint keeps working as it is.</p><form class="acts" data-form="change">${passField("New decoy passcode")}${err}<button class="btn pri">Save</button><button type="button" class="btn bare" data-do="close">Cancel</button></form>`);
    if (st.sheet === "data") return wrap(`<h3>What the decoy shows</h3>${data()}<button class="btn pri" data-do="close">Done</button>`);
    if (st.sheet === "off") return wrap(`<h3>Turn off decoy?</h3><p class="muted">The decoy and its passcode are deleted.${st.bio && st.opens === "decoy" ? " Your fingerprint will open your budget again." : ""}</p><div class="acts"><button class="btn red" data-do="turnOff">Turn off decoy</button><button class="btn bare" data-do="close">Keep it</button></div>`);
    return "";
  }

  const scan = () => st.scanned ? `<div class="shade"><div class="finger" role="dialog" aria-modal="true" aria-label="Fingerprint"><h3>${st.scanned.title}</h3><p class="muted">Touch the sensor</p><button class="touch" data-do="touch" aria-label="Touch the fingerprint sensor">${fp}</button><button class="btn bare" data-do="cancelScan">Cancel</button></div></div>` : "";

  function lock() {
    return `<div class="lock"><button class="logo" id="logo" aria-label="FluidBudgeting"><img src="logo.png" alt="" draggable="false"></button><h3>FluidBudgeting</h3><p class="muted">Locked</p>
      <form class="acts" style="width:100%" data-form="unlock">${passField("Passphrase")}${st.err ? `<p class="err" role="alert">${st.err}</p>` : ""}<button class="btn pri">Unlock</button>${st.bio ? `<button type="button" class="btn" data-do="finger">Unlock with fingerprint</button>` : ""}</form></div>`;
  }

  function home() {
    const b = BUDGETS[st.open];
    return `<div class="page"><div class="top"><h3>Home</h3></div><section class="card"><p class="muted">Net worth</p><p class="net">${b.net}</p></section>
      <section class="card"><h3>Accounts</h3><div>${b.rows.map(([n, v]) => `<div class="row"><span>${n}</span><b>${v}</b></div>`).join("")}</div></section>
      <div class="home">${st.open === "real" ? `<button class="btn" data-do="settings">Settings</button>` : ""}<button class="btn" data-do="lock">Lock the app</button></div></div>`;
  }

  function draw(focus) {
    screen.innerHTML = { settings, lock, home }[st.view]() + sheet() + scan();
    $("#tries").innerHTML = TRIES.map(([k, s]) => `<li class="${st.done[k] ? "done" : ""}">${s}</li>`).join("");
    $("#status").textContent = st.view === "lock"
      ? `Made-up passphrase for your budget: ${REAL}.${st.on ? ` Decoy passcode: ${st.pass}.` : ""}`
      : st.view === "home" ? `You're looking at ${st.open === "real" ? "your budget" : "the decoy. Nothing in the app says so"}.` : "";
    const f = focus && $(focus, screen);
    if (f) f.focus({ preventScroll: true });
  }

  const set = (o, focus) => { Object.assign(st, o); draw(focus); };
  const ask = (title, then) => set({ scanned: { title, then }, err: "" }, ".touch");
  const enter = (open, k) => { if (k) st.done[k] = true; set({ view: "home", open, err: "", draft: {}, held: false, show: false }); };
  const lockNow = () => set({ view: "lock", sheet: null, held: false, err: "", draft: {}, show: false });
  function checkCode(c) {
    if (c.length < 4) return "Use at least 4 characters.";
    if (c === REAL) return "That's your real passphrase. Choose a different one.";
    return "";
  }
  function unlockByFinger() {
    const held = st.held;
    ask("Unlock FluidBudgeting", () => {
      if (!st.on) return enter("real");
      if (st.mixed) return enter("decoy");
      if (st.opens === "decoy") return enter("decoy", "fpDecoy");
      enter(held ? "decoy" : "real", held ? "hold" : "fpReal");
    });
  }

  const DO = {
    setup: () => set({ sheet: "setup", step: 1, draft: { opens: "real" }, err: "", show: false }, "#code"),
    back: () => set({ step: 1, err: "" }, "#code"),
    close: () => set({ sheet: null, err: "", draft: {}, show: false }),
    show: () => { st.draft.pass = $("#code").value; set({ show: !st.show }, "#code"); },
    finish: () => {
      const save = () => { st.done.setup = true; set({ on: true, pass: st.draft.pass, opens: st.draft.opens, step: 3 }); };
      st.bio ? ask("Set up your decoy", save) : save();
    },
    saveOpens: () => ask("Change what fingerprint opens", () => { if (st.mixed) st.done.fix = true; set({ opens: st.draft.opens, sheet: null, mixed: false }); }),
    turnOff: () => { const end = () => set({ on: false, pass: "", opens: "real", sheet: null }); st.bio && st.opens === "decoy" ? ask("Set fingerprint to your budget", end) : end(); },
    bio: () => st.bio ? set({ bio: false, opens: "real" }) : ask("Turn on fingerprint unlock", () => set({ bio: true })),
    touch: () => { const t = st.scanned.then; st.scanned = null; t(); },
    cancelScan: () => set({ scanned: null, held: false, err: st.view === "lock" ? "" : st.sheet ? "Fingerprint wasn't confirmed, so nothing changed." : "" }),
    finger: unlockByFinger,
    lock: lockNow,
    home: () => set({ view: "home", open: "real" }),
    settings: () => set({ view: "settings" }),
  };

  screen.addEventListener("click", (e) => {
    const b = e.target.closest("[data-do],[data-sheet],[data-opens],[data-source]");
    if (!b) return;
    const d = b.dataset;
    if (d.do) DO[d.do]();
    else if (d.sheet) set({ sheet: d.sheet, draft: { opens: st.opens }, err: "", show: false });
    else if (d.opens) { st.draft.opens = d.opens; set({ err: "" }, `[data-opens=${d.opens}]`); }
    else set({ source: d.source }, `[data-source=${d.source}]`);
  });
  screen.addEventListener("change", (e) => {
    const v = e.target.dataset.hide;
    if (v) set({ more: true, hidden: e.target.checked ? [...st.hidden, v] : st.hidden.filter((x) => x !== v) }, `[data-hide="${v}"]`);
  });
  screen.addEventListener("submit", (e) => {
    e.preventDefault();
    const c = $("#code").value;
    st.draft.pass = c;
    const kind = e.target.dataset.form;
    if (kind === "unlock") {
      if (c === REAL) { enter("real"); return st.mixed && set({ sheet: "fix", draft: { opens: "real" } }); }
      if (st.on && c === st.pass) return enter("decoy");
      return set({ err: "Wrong passphrase" }, "#code");
    }
    const err = checkCode(c);
    if (err) return set({ err }, "#code");
    if (kind === "code") set({ step: 2, err: "" });
    else set({ pass: c, sheet: null, err: "", draft: {} });
  });

  // Hold the logo for a second. Nothing on screen says it worked; the fingerprint prompt opens.
  let timer;
  const press = () => { const l = $("#logo"); if (!l || !st.bio || st.scanned) return; l.classList.add("held"); clearTimeout(timer); timer = setTimeout(() => { st.held = true; unlockByFinger(); }, 900); };
  const release = () => { clearTimeout(timer); $("#logo")?.classList.remove("held"); };
  screen.addEventListener("pointerdown", (e) => e.target.closest("#logo") && press());
  for (const n of ["pointerup", "pointercancel"]) addEventListener(n, release);
  screen.addEventListener("contextmenu", (e) => e.target.closest("#logo") && e.preventDefault());
  screen.addEventListener("keydown", (e) => {
    if (e.key === "Escape") return st.scanned ? DO.cancelScan() : st.sheet && DO.close();
    if (!e.repeat && (e.key === " " || e.key === "Enter") && e.target.id === "logo") press();
    const o = e.target.closest?.("[role=radio]");
    if (o && /^Arrow/.test(e.key)) { e.preventDefault(); const all = [...o.parentNode.querySelectorAll("[role=radio]")]; all[(all.indexOf(o) + 1) % all.length].click(); }
  });
  screen.addEventListener("keyup", (e) => e.target.id === "logo" && release());
  $("#restart").addEventListener("click", () => { st = fresh(); draw(); });
  $("#mixed").addEventListener("click", () => { st = { ...fresh(), done: st.done, view: "lock", on: true, pass: "2468", mixed: true }; draw(); });
  draw();
}
