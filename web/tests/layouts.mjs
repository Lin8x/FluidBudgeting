// Screenshot test for the adaptive layout (mockups/adaptive-layout, lib/layout.svelte.ts).
// Resizes one live window through every window shape and checks that the app picks the right
// layout, nothing spills sideways, and the open screen, selection and typing survive each change.
// Screenshots of every shape and screen land in tests/out/layouts/ for a look.
//   npm run build && node tests/layouts.mjs        (uses system Chrome or Playwright's Chromium)
import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const webDir = fileURLToPath(new URL("..", import.meta.url));
const out = fileURLToPath(new URL("./out/layouts/", import.meta.url));
mkdirSync(out, { recursive: true });

// [name, width, height, layout, nav, panes]: narrow-tall, medium, wide, very wide, short-wide and very short.
const SHAPES = [
  ["phone", 390, 844, "phone", "bottom", "1"],
  ["narrow-window", 420, 900, "phone", "bottom", "1"],
  ["foldable", 720, 800, "medium", "rail", "2"],
  ["half-screen", 640, 900, "medium", "rail", "1"],
  ["tablet-portrait", 820, 1180, "medium", "rail", "2"],
  ["laptop", 1440, 900, "wide", "sidebar", "2"],
  ["very-wide", 1920, 1080, "verywide", "sidebar", "3"],
  ["ultrawide", 2560, 1080, "verywide", "sidebar", "3"],
  ["phone-sideways", 844, 390, "short", "rail", "2"],
  ["short-window", 1280, 440, "short", "rail", "2"],
  ["split-top-bottom", 1440, 340, "short", "rail", "2"],
];

const port = 4198;
const server = spawn("node_modules/.bin/vite", ["preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { stdio: "ignore", cwd: webDir });
const fail = (m) => { console.error("FAIL:", m); process.exitCode = 1; };
let browser;
try {
  for (let i = 0; i < 60; i++) {
    if (await fetch(`http://127.0.0.1:${port}/`).then((r) => r.ok, () => false)) break;
    await sleep(500);
  }
  browser = await chromium.launch({ channel: process.env.FB_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.goto(`http://127.0.0.1:${port}/`);

  // A vault with sample data.
  const PASS = "correct horse battery";
  await page.fill("#pass", PASS);
  await page.fill("#pass2", PASS);
  await page.check(".kinds input[type=radio] >> nth=1");
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  await page.waitForSelector('[aria-labelledby="ob-title"]', { timeout: 10_000 });
  await page.getByRole("button", { name: "Skip intro" }).click();
  await sleep(300);

  const attrs = () => page.evaluate(() => ({ ...document.documentElement.dataset }));
  const visible = (sel) => page.evaluate((s) => [...document.querySelectorAll(s)].some((e) => e.getClientRects().length && getComputedStyle(e).visibility !== "hidden"), sel);
  const overflow = () => page.evaluate(() => {
    const el = document.getElementById("main");
    return { page: document.documentElement.scrollWidth - innerWidth, main: el ? el.scrollWidth - el.clientWidth : 0 };
  });
  const goSection = async (n) => { await page.keyboard.press(`Control+${n}`); await sleep(350); };

  // Open Transactions, pick a row and start typing in search, so the state can be checked after each resize.
  await goSection(2);
  await page.getByRole("tab", { name: "Transactions" }).click();
  await page.waitForSelector("table.data tbody tr");
  await page.fill('input[type="search"]', "");
  await page.click("table.data tbody tr >> nth=2");
  const picked = (await page.textContent("table.data tbody tr.sel td >> nth=1"))?.trim();
  if (!picked) fail("no transaction selected on a wide window");

  for (const [name, w, h, l, nav, panes] of SHAPES) {
    await page.setViewportSize({ width: w, height: h });
    await sleep(400);
    const a = await attrs();
    const tag = `${name} ${w}×${h}`;
    if (a.layout !== l || a.nav !== nav || a.panes !== panes) fail(`${tag}: got ${a.layout}/${a.nav}/${a.panes}, want ${l}/${nav}/${panes}`);
    if (nav === "bottom" && !(await visible(".tabbar"))) fail(`${tag}: no bottom bar`);
    if (nav !== "bottom" && !(await visible(".sidebar"))) fail(`${tag}: no sidebar or rail`);
    if (nav !== "bottom" && (await visible(".tabbar"))) fail(`${tag}: bottom bar on a roomy window`);

    // Transactions: the selection survives, as a side pane or a sheet.
    const where = panes === "1" ? "dialog.sheet[open]" : "aside.detail h2";
    if (!(await visible(where))) fail(`${tag}: the selected transaction isn't open (${where})`);
    else if (panes !== "1" && (await page.textContent("aside.detail h2"))?.trim() === "") fail(`${tag}: empty detail`);
    if (panes === "3" && !(await visible("aside.extra"))) fail(`${tag}: no third pane`);
    await page.screenshot({ path: `${out}${name}-transactions.png` });

    // Home and Settings at this size.
    if (panes === "1") await page.keyboard.press("Escape").then(() => sleep(200));
    for (const [n, screen] of [[1, "home"], [6, "settings"]]) {
      await goSection(n);
      const o = await overflow();
      if (o.page > 1 || o.main > 1) fail(`${tag}: ${screen} spills sideways by ${Math.max(o.page, o.main)}px`);
      await page.screenshot({ path: `${out}${name}-${screen}.png` });
    }
    // Back to Transactions (leaving it cleared the selection) and pick the same row again.
    await goSection(2);
    await page.waitForSelector("table.data tbody tr");
    await page.click("table.data tbody tr >> nth=2");
    await sleep(200);
  }

  // Typing survives a layout change: type a search on a laptop, shrink to a phone, and it's still there.
  await page.setViewportSize({ width: 1440, height: 900 });
  await sleep(300);
  if (await visible("dialog.sheet[open]")) await page.keyboard.press("Escape");
  await page.fill('input[type="search"]', "a");
  await page.setViewportSize({ width: 390, height: 844 });
  await sleep(400);
  if ((await page.inputValue('input[type="search"]')) !== "a") fail("search text was lost when the layout changed");
  console.log(`checked ${SHAPES.length} shapes; screenshots in tests/out/layouts/`);
  if (!process.exitCode) console.log("layouts passed");
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await browser?.close();
  server.kill();
}
