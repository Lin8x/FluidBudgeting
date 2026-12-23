{
  const I = window.FluidIcons, $ = (id) => document.getElementById(id);
  const cache = {};
  const uri = (s) => "data:image/svg+xml," + encodeURIComponent(s);
  const src = (id, o = {}) => (cache[id + JSON.stringify(o)] ??= uri(I.svg(id, o)));
  const pic = (u, w, alt = "", extra = "") => `<img src="${u}" width="${w}" height="${w}" alt="${alt}" style="${extra}">`;
  const store = { get(k) { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } }, set(k, v) { try { localStorage.setItem(k, JSON.stringify(v)); } catch {} } };
  const saved = store.get("fb.icons") || {};
  const S = { id: I.list.some((c) => c.id === saved.id) ? saved.id : "pillars", likes: (saved.likes || []).filter((x) => I.list.some((c) => c.id === x)), alt: "default", plat: "macos", fail: false };
  const name = (id) => I.list.find((c) => c.id === id).name;

  const G = {
    home: "M3 10.5 10 4l7 6.5M5 9v7h4v-4h2v4h4V9", activity: "M4 6h12M4 10h12M4 14h8", target: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 6.5a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7zM10 9.8v.4", bank: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14", sparkle: "M10 3l1.6 4.4L16 9l-4.400 1.600L10 15l-1.600-4.400L4 9l4.400-1.600z",
    sliders: "M4 6h7M15 6h1M4 14h1M9 14h7M13 4v4M7 12v4", brush: "M16 4 9.500 10.500M9.500 10.500c-2-.8-3.800.4-4 2.500-.1 1.400-.6 2-1.500 2.500 3 1 6.300 0 6.500-2.600.1-1-.3-1.900-1-2.400z", user: "M10 3.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM4 16.5c.8-3 3.200-4.500 6-4.500s5.200 1.500 6 4.500", toggle: "M6.5 6.5h7a3.500 3.500 0 0 1 0 7h-7a3.500 3.500 0 0 1 0-7zM13.500 8.500a1.500 1.500 0 1 0 0 3 1.500 1.500 0 0 0 0-3z", shield: "M10 2.5 16 5v5c0 4-3 6.500-6 7.500-3-1-6-3.500-6-7.500V5z", cloud: "M6 15.5a3.500 3.500 0 0 1-.4-7A4.500 4.500 0 0 1 14.300 7 3.300 3.300 0 0 1 14 15.500z", download: "M10 3v10M6 9l4 4 4-4M4 16.5h12", import: "M10 3v9M6.500 8.500 10 12l3.500-3.500M4 14v2.500h12V14", sync: "M15.500 7.500A6 6 0 0 0 4.600 7M4.500 12.500A6 6 0 0 0 15.400 13M15.500 3.500v4h-4M4.500 16.500v-4h4", info: "M10 9v5.500M10 5.500v.2",
    plus: "M10 4v12M4 10h12", search: "M8.5 3.5a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12.200 12.200 16.500 16.500", edit: "M12.5 4.5l3 3L8 15H5v-3z", trash: "M4 6h12M8 6V4h4v2M5.500 6l.8 10.500h7.400L14.500 6", lock: "M6 9V6.500a4 4 0 0 1 8 0V9M4.500 9h11v8h-11z", eye: "M2 10s3-5.500 8-5.500S18 10 18 10s-3 5.500-8 5.500S2 10 2 10zm8-2.500a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5z",
  };
  const tile = (g, c, w = 28) => pic(uri(I.tile(G[g], c, w * 2)), w);
  const SET = [["General", "sliders", "gray"], ["Appearance", "brush", "pink"], ["Profile", "user", "blue"], ["Features", "toggle", "green"], ["Security and privacy", "shield", "red"], ["Bank connections", "bank", "teal"], ["Sync and devices", "cloud", "indigo"], ["Backups", "download", "orange"], ["Import and export", "import", "purple"], ["About and updates", "sync", "graphite"], ["Diagnostics", "info", "gray"]];
  const NAV = [["Home", "home", "blue"], ["Activity", "activity", "orange"], ["Plan", "target", "red"], ["Wealth", "bank", "teal"], ["Insights", "sparkle", "purple"], ["Settings", "sliders", "gray"]];
  const ALTS = [["default", "Default"], ["dark", "Dark"], ["light", "Light"], ["minimal", "Minimal"], ["ocean", "Ocean"], ["mint", "Mint"], ["sunset", "Sunset"], ["grape", "Grape"], ["rose", "Rose"]];
  const PLAT = {
    macos: ["macOS", "Changes the Dock icon while FluidBudgeting is open. macOS keeps the default icon in Finder, and in the Dock when the app is closed."],
    windows: ["Windows", "Changes the window and taskbar icon while the app is open. The Start menu and shortcuts keep the default icon."],
    linux: ["Linux", "Changes the window icon on X11. On Wayland the desktop chooses the icon, so it may not change. The app menu keeps the default icon."],
    android: ["Android", "Changes the icon on your home screen. Some launchers take a few seconds, and you may need to add the shortcut again."],
    ios: ["iPhone and iPad", "Changes the icon on your Home Screen. iOS shows a short message when it's done."],
    web: ["Web", "Changes the browser tab icon. If you installed the web app, it keeps the icon it was installed with."],
  };

  const GROUPS = [["bars", "Bars, from Tide"], ["wallet", "Wallet"], ["ring", "Spending ring"]];

  const press = (el, on) => el.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(on(b))));
  function concepts() {
    const card = (c) => `<div class="concept" ${c.id === S.id ? "data-on" : ""}><button role="radio" aria-checked="${c.id === S.id}" tabindex="${c.id === S.id ? 0 : -1}" data-id="${c.id}">${`<img src="${src(c.id)}" width="220" height="220" style="margin:0 auto;height:auto" alt="">`}<b>${c.name}</b><small>${c.idea}</small></button><button class="heart" data-like="${c.id}" aria-pressed="${S.likes.includes(c.id)}" aria-label="Refine ${c.name}"><svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.800"><path d="M12 20S4 15 4 9.200A4.200 4.200 0 0 1 12 7a4.200 4.200 0 0 1 8 2.200C20 15 12 20 12 20z"/></svg></button></div>`;
    $("concepts").innerHTML = GROUPS.map(([g, t]) => `<h2>${t}</h2><div class="concepts">${I.list.filter((c) => c.group === g).map(card).join("")}</div>`).join("");
    picks();
  }
  function picks() { $("picks").textContent = `Main icon: ${name(S.id)}.` + (S.likes.length ? ` Refine: ${S.likes.map(name).join(", ")}.` : ""); $("copy").textContent = "Copy my picks"; }
  const mark = () => store.set("fb.icons", { id: S.id, likes: S.likes });

  function pickConcept(id, focus) {
    S.id = id; S.alt = "default"; mark();
    document.querySelectorAll(".concept").forEach((d) => { const b = d.firstElementChild, on = b.dataset.id === id; d.toggleAttribute("data-on", on); b.setAttribute("aria-checked", on); b.tabIndex = on ? 0 : -1; if (on && focus) b.focus(); });
    picks(); below();
  }
  // Arrow keys move inside a radio group.
  const arrows = (el, attr, act) => el.addEventListener("keydown", (e) => {
    const d = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]; if (!d) return;
    const all = [...el.querySelectorAll("[role=radio]")], i = all.indexOf(e.target); if (i < 0) return;
    e.preventDefault(); act(all[(i + d + all.length) % all.length].dataset[attr], true);
  });

  function pickAlt(v, focus) {
    if (S.fail) { $("err").hidden = false; $("err").textContent = "The icon couldn't be changed. Your current icon is still in use. Try again."; return; }
    S.alt = v; settings(); if (focus) $("alts").querySelector("[aria-checked=true]").focus();
  }
  function settings() {
    $("err").hidden = true;
    const own = I.list.find((c) => c.id === S.id).bg.join();
    // Leave out a color that is the same as the default.
    $("alts").innerHTML = ALTS.filter(([v]) => !I.BG[v] || v === "light" || v === "dark" || I.BG[v].join() !== own).map(([v, n]) => `<button role="radio" aria-checked="${S.alt === v}" tabindex="${S.alt === v ? 0 : -1}" data-alt="${v}">${pic(src(S.id, { variant: v }), 72)}${n}</button>`).join("");
    $("note").textContent = PLAT[S.plat][1];
    const u = (o = {}) => src(S.id, { variant: S.alt, ...o });
    const mid = (img, label) => `<div class="mid">${img}<span>${label}</span></div>`;
    const phone = (shape) => mid(pic(u({ full: true }), 76, "", `border-radius:${shape};box-shadow:0 3px 10px #0005`), "FluidBudgeting") + `<div class="dock"><i></i><i></i><i></i><i></i></div>`;
    $("home").innerHTML = {
      macos: () => mid(pic(u(), 150), "In the Dock") + `<div class="dock"><i></i>${pic(u(), 54)}<i></i><i></i></div>`,
      windows: () => mid(pic(u(), 120), "On the taskbar") + `<div class="dock flat"><i></i>${pic(u({ small: true }), 32)}<i></i><i></i></div>`,
      linux: () => mid(pic(u(), 120), "In the task manager") + `<div class="dock flat"><i></i>${pic(u({ small: true }), 32)}<i></i></div>`,
      android: () => phone("50%"), ios: () => phone("22.500%"),
      web: () => `<div class="tab">${pic(u({ small: true }), 18)}<span>FluidBudgeting</span></div>` + mid(pic(u(), 120), "In the browser tab"),
    }[S.plat]();
  }

  const SZ = [16, 24, 32, 48, 64, 128];
  function below() {
    settings();
    const best = (s, v) => src(S.id, { small: s <= 32, variant: v || "default" });
    $("sizes").innerHTML = [["#ffffff", 0], ["#1c1c1e", 1], ["#2b6fd6", 1], ["linear-gradient(120deg,#f6b05c,#e0506e 55%,#5a4bc0)", 1]].map(([b, d]) => `<div style="background:${b};color:${d ? "#fff" : "#1d1d1f"}">${SZ.map((s) => `<figure>${pic(best(s), s)}${s}</figure>`).join("")}</div>`).join("");
    const fig = (img, t) => `<figure>${img}${t}</figure>`;
    const full = (w, r, v) => pic(src(S.id, { full: true, variant: v || "default" }), w, "", `border-radius:${r}`);
    const mono = (w, c, bg, r) => pic(uri(I.mono(S.id, c, w * 2, 0.86)), w, "", `background:${bg};border-radius:${r}`);
    const bg = I.list.find((c) => c.id === S.id).bg, pale = bg[0] === "#ffffff" || bg[0] === "#fff1d6" || bg[0] === "#f4fbff" || bg[0] === "#c9ecff";
    $("plats").innerHTML = [
      ["Android", fig(full(64, "50%"), "Round") + fig(full(64, "30%"), "Adaptive") + fig(mono(64, "#0b3d91", "#cfe0ff", "50%"), "Themed") + `<figure><div class="banner" style="background:linear-gradient(${bg});color:${pale ? "#1d2a40" : "#fff"}">${pic(uri(I.object(S.id, 160)), 84)}<span>Fluid<br>Budgeting</span></div>TV banner (Android asks for the app name here)</figure>`],
      ["iPhone and iPad", fig(full(64, "22.500%"), "Light") + fig(full(64, "22.500%", "dark"), "Dark") + fig(mono(64, "#e8ecf4", "linear-gradient(#3a3d46,#101114)", "22.500%"), "Tinted")],
      ["macOS", fig(pic(src(S.id), 100), "Icon, up to 1024 px") + fig(pic(best(32), 32), "32") + fig(pic(best(16), 16), "16")],
      ["Windows", fig(`<div style="background:#1b2230;border-radius:6px;padding:14px">${pic(src(S.id), 68)}</div>`, "Start tile") + fig(pic(best(48), 48), "48") + fig(pic(best(24), 24), "24") + fig(pic(best(16), 16), "16")],
      ["Linux", fig(pic(src(S.id), 80), "App menu") + fig(mono(28, "#2e3436", "#f3f3f3", "6px"), "Symbolic") + fig(mono(28, "#ffffff", "#303030", "6px"), "Symbolic, dark")],
      ["Web", fig(pic(best(16), 16), "Favicon") + fig(full(64, "0"), "Maskable") + fig(full(64, "22.500%"), "Apple touch")],
    ].map(([t, r]) => `<div class="card"><h3>${t}</h3><div class="row">${r}</div></div>`).join("");
    $("family").innerHTML = `<figure>${pic(src(S.id), 170)}FluidBudgeting</figure><figure>${pic(src("messages"), 170)}FluidMessages (sketch)</figure>`;
  }

  // Fixed parts
  $("nav").innerHTML = SET.map(([n, g, c]) => `<button ${n === "Appearance" ? 'aria-current="page"' : ""}>${tile(g, c, 26)}<span>${n}</span></button>`).join("");
  $("platform").innerHTML = Object.entries(PLAT).map(([k, v]) => `<button data-v="${k}" aria-pressed="${k === S.plat}">${v[0]}</button>`).join("");
  $("sections").innerHTML = NAV.map(([n, g, c]) => `<span>${tile(g, c, 36)}${n}</span>`).join("");
  $("tools").innerHTML = [["plus", "Add"], ["search", "Search"], ["edit", "Edit"], ["trash", "Delete"], ["sync", "Sync"], ["eye", "Show"], ["lock", "Lock"]].map(([g, n]) => `<span><svg width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.600" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${G[g]}"/></svg>${n}</span>`).join("");
  $("avs").innerHTML = I.avatars.map((n, i) => `<figure>${pic(uri(I.avatar(i, 144)), 72)}${n}</figure>`).join("");
  $("empties").innerHTML = [["receipt", "No transactions yet"], ["envelope", "No budgets yet"], ["target", "No goals yet"], ["leather", "No accounts yet"], ["gauge", "Not enough data yet"]].map(([k, t]) => `<figure>${pic(uri(I.object(k, 220)), 110)}${t}</figure>`).join("");
  concepts(); below();

  $("concepts").addEventListener("click", (e) => {
    const like = e.target.closest("[data-like]"), c = e.target.closest("[data-id]");
    if (like) { const id = like.dataset.like, on = S.likes.includes(id); S.likes = on ? S.likes.filter((x) => x !== id) : [...S.likes, id]; like.setAttribute("aria-pressed", String(!on)); mark(); picks(); }
    else if (c) pickConcept(c.dataset.id);
  });
  arrows($("concepts"), "id", pickConcept);
  $("alts").addEventListener("click", (e) => { const b = e.target.closest("[data-alt]"); if (b) pickAlt(b.dataset.alt, true); });
  arrows($("alts"), "alt", pickAlt);
  const seg = (id, act) => $(id).addEventListener("click", (e) => { const b = e.target.closest("button"); if (!b) return; press($(id), (x) => x === b); act(b.dataset.v); });
  seg("platform", (v) => { S.plat = v; settings(); });
  seg("state", (v) => { S.fail = v === "fail"; $("err").hidden = true; });
  seg("theme", () => {});
  seg("scheme", (v) => { if (v) document.documentElement.dataset.theme = v; else delete document.documentElement.dataset.theme; });
  $("copy").addEventListener("click", async () => { try { await navigator.clipboard.writeText($("picks").textContent); $("copy").textContent = "Copied"; } catch { $("copy").textContent = "Couldn't copy, select the text instead"; } });
}
