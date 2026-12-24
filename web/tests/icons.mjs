// Screenshot tests for the app icon: the picker in Settings, and the real exports at their real
// sizes on light, dark and colored backgrounds.
//   npm run build && node tests/icons.mjs            compare with tests/screenshots/
//   npm run build && node tests/icons.mjs --update   save new ones (look at them before committing)
// Text is hidden in the pictures, so different system fonts on CI don't matter.
import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const webDir = fileURLToPath(new URL("..", import.meta.url));
const root = fileURLToPath(new URL("../..", import.meta.url));
const shots = fileURLToPath(new URL("./screenshots/", import.meta.url));
const update = process.argv.includes("--update");
const port = 4198;
const url = `http://127.0.0.1:${port}/`;
const server = spawn("node_modules/.bin/vite", ["preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { stdio: "ignore", cwd: webDir });
const fail = (m) => { console.error("FAIL:", m); process.exitCode = 1; };
const data = (path) => `data:image/png;base64,${readFileSync(root + path).toString("base64")}`;
let browser;

/** Compare with the saved picture: small differences in smoothing are fine, moved or missing art isn't. */
async function compare(name, png) {
  const file = `${shots}${name}.png`;
  if (update || !existsSync(file)) {
    if (!update) return fail(`${name}: no saved picture. Run with --update.`);
    mkdirSync(shots, { recursive: true });
    return writeFileSync(file, png);
  }
  const page = await browser.newPage();
  const r = await page.evaluate(async (pics) => {
    const [a, b] = await Promise.all(pics.map(async (p) => {
      const i = new Image();
      i.src = "data:image/png;base64," + p;
      await i.decode();
      const c = new OffscreenCanvas(i.width, i.height).getContext("2d");
      c.drawImage(i, 0, 0);
      return c.getImageData(0, 0, i.width, i.height);
    }));
    if (a.width !== b.width || a.height !== b.height) return { size: `${b.width}x${b.height}, was ${a.width}x${a.height}` };
    let off = 0;
    for (let i = 0; i < a.data.length; i += 4) if (Math.max(...[0, 1, 2].map((k) => Math.abs(a.data[i + k] - b.data[i + k]))) > 40) off++;
    return { off: off / (a.width * a.height) };
  }, [readFileSync(file).toString("base64"), png.toString("base64")]);
  await page.close();
  if (r.size || r.off > 0.01) {
    const now = file.replace(/\.png$/, ".actual.png");
    writeFileSync(now, png);
    fail(`${name} looks different (${r.size ?? (r.off * 100).toFixed(1) + "% of pixels"}). See ${now}. If it's meant to, run with --update.`);
  } else console.log(`${name}: matches`);
}

try {
  for (let i = 0; i < 60; i++) {
    if (await fetch(url).then((r) => r.ok, () => false)) break;
    await sleep(250);
  }
  browser = await chromium.launch({ channel: process.env.FB_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
  const ctx = await browser.newContext({ viewport: { width: 1180, height: 780 }, reducedMotion: "reduce", colorScheme: "light" });
  const page = await ctx.newPage();
  page.setDefaultTimeout(15_000);
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.goto(url);
  await page.fill("#pass", "correct horse battery");
  await page.fill("#pass2", "correct horse battery");
  await page.click("button.primary.big");
  await page.getByRole("button", { name: "Skip intro" }).click({ timeout: 60_000 });
  // Leaving the intro ends on Home.
  await page.waitForSelector('[aria-labelledby="ob-title"]', { state: "detached" });
  await sleep(800);

  // ---- the picker ----
  await page.keyboard.press("Control+,");
  await page.getByRole("button", { name: "Appearance", exact: true }).click();
  const icon = (v) => page.locator(`[data-icon="${v}"]`);
  const favicon = () => page.getAttribute('link[rel="icon"]', "href");
  for (const v of ["dark", "ocean", "minimal", "mint", "sunset", "grape", "rose"]) {
    await icon(v).click();
    await page.waitForFunction((v) => document.querySelector(`[data-icon="${v}"]`)?.getAttribute("aria-checked") === "true", v);
    if (!(await favicon()).includes(`/app/${v}-32.png`)) fail(`the tab icon didn't change to ${v}`);
  }
  await icon("rose").focus();
  await page.keyboard.press("ArrowRight");
  await page.waitForFunction(() => document.querySelector('[data-icon="default"]')?.getAttribute("aria-checked") === "true");
  if (!(await favicon()).endsWith("favicon.svg")) fail("arrow keys didn't go back to the default icon");
  if (!(await page.locator("#app-icon-note").textContent()).includes("tab icon")) fail("the note about this platform is missing");
  const broken = await page.evaluate(async () => {
    const all = [...document.images];
    await Promise.all(all.map((i) => i.decode().catch(() => {})));
    return all.filter((i) => !i.naturalWidth).map((i) => i.src);
  });
  if (broken.length) fail("pictures don't load: " + broken.join(", "));

  await page.addStyleTag({ content: "[data-icon] span { color: transparent !important; } .icons { width: 560px; } * { transition: none !important; }" });
  const picker = page.locator(".icons");
  await page.mouse.move(0, 0);
  await compare("icon-picker-light", await picker.screenshot());
  await page.emulateMedia({ colorScheme: "dark" });
  await compare("icon-picker-dark", await picker.screenshot());
  await page.emulateMedia({ colorScheme: "light" });

  // The choice survives a reload.
  await icon("mint").click();
  await sleep(200);
  await page.reload();
  await page.waitForSelector("#pass");
  if (!(await favicon()).includes("/app/mint-32.png")) fail("the chosen icon was forgotten after a reload");

  // ---- the exported icons at their real sizes ----
  const linux = (s) => data(`packaging/linux/icons/hicolor/${s}x${s}/apps/io.github.lin8x.fluidbudgeting.png`);
  const row = [16, 22, 24, 32, 48, 64, 128].map((s) => `<img width="${s}" height="${s}" src="${linux(s)}">`).join("") + ["dark-32", "mint-32", "minimal-32"].map((v) => `<img width="32" height="32" src="${data(`web/public/icons/app/${v}.png`)}">`).join("");
  const sheet = await ctx.newPage();
  const grounds = ["#ffffff", "#1c1c1e", "#2b6fd6", "linear-gradient(90deg,#f6b05c,#e0506e,#5a4bc0)"];
  await sheet.setContent(`<style>body{margin:0;width:640px}div{display:flex;align-items:end;gap:16px;padding:14px;height:128px}</style>${grounds.map((g) => `<div style="background:${g}">${row}</div>`).join("")}`);
  await sheet.evaluate(() => Promise.all([...document.images].map((i) => i.decode())));
  await compare("icon-sizes", await sheet.locator("body").screenshot());

  // Even at 16 px, the wallet has to stand out from the tile behind it.
  const contrast = await sheet.evaluate(async () => {
    const i = document.images[0], c = new OffscreenCanvas(16, 16).getContext("2d");
    c.drawImage(i, 0, 0);
    const at = (x, y) => [...c.getImageData(x, y, 1, 1).data].slice(0, 3);
    const lum = (p) => p.map((v) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, k) => s + v * [0.2126, 0.7152, 0.0722][k], 0);
    const [wallet, tile] = [lum(at(6, 11)), lum(at(8, 1))];
    return (Math.max(wallet, tile) + 0.05) / (Math.min(wallet, tile) + 0.05);
  });
  if (contrast < 3) fail(`the wallet is hard to see at 16 px (contrast ${contrast.toFixed(1)})`);
  if (!process.exitCode) console.log(update ? "icon pictures saved" : "icon tests passed");
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await browser?.close();
  server.kill();
}
