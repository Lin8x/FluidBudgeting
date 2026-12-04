// End-to-end check in a real browser: create a vault, visit every view, set a decoy,
// prove the decoy shows different numbers and the real data survives a reload.
//   npm run build && node tests/e2e.mjs        (uses system Chrome or Playwright's Chromium)
import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const webDir = fileURLToPath(new URL("..", import.meta.url));

const port = 4199;
const server = spawn("node_modules/.bin/vite", ["preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { stdio: "ignore", cwd: webDir });
const fail = (m) => { console.error("FAIL:", m); process.exitCode = 1; };
let browser;
try {
  for (let i = 0; i < 60; i++) {
    if (await fetch(`http://127.0.0.1:${port}/`).then((r) => r.ok, () => false)) break;
    await sleep(500);
  }
  browser = await chromium.launch({ channel: process.env.FB_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
  const page = await browser.newPage();
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.goto(`http://127.0.0.1:${port}/`);

  const REAL = "correct horse battery";
  const DECOY = "1234-decoy";
  await page.fill("#pass", REAL);
  await page.fill("#pass2", REAL);
  await page.getByRole("radio", { name: /Sample data/ }).check();
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  // A new vault opens the intro; check it renders, then skip it.
  await page.waitForSelector('[aria-labelledby="ob-title"]', { timeout: 10_000 });
  await page.getByRole("button", { name: "Skip intro" }).click();
  const realNet = (await page.textContent("[data-nw]")).trim();
  console.log("real net worth:", realNet);

  for (const n of [2, 3, 4, 5, 6, 7, 8, 9, 1]) {
    await page.keyboard.press(`Control+${n}`);
    await sleep(300);
  }

  await page.keyboard.press("Control+,");
  await page.getByRole("button", { name: "Security and privacy" }).click();
  await page.fill('input[aria-label="Decoy passcode"]', DECOY);
  await page.getByRole("button", { name: /decoy/i }).first().click();
  await sleep(1500);

  await page.keyboard.press("Control+l");
  await page.waitForSelector("#pass");
  await page.fill("#pass", "wrong passphrase");
  await page.click("button.primary.big");
  await page.waitForSelector('[role="alert"]', { timeout: 30_000 });

  await page.fill("#pass", DECOY);
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  const decoyNet = (await page.textContent("[data-nw]")).trim();
  console.log("decoy net worth:", decoyNet);
  if (decoyNet === realNet) fail("decoy shows the real numbers");

  await page.keyboard.press("Control+l");
  await page.reload();
  await page.waitForSelector("#pass");
  await page.fill("#pass", REAL);
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  const again = (await page.textContent("[data-nw]")).trim();
  if (again !== realNet) fail(`real data changed after reload: ${again} vs ${realNet}`);

  // One press leaves sample data and opens the full setup, with a working Back button.
  await page.getByRole("button", { name: /Start my own budget|Start mine/ }).click();
  await page.waitForSelector('[aria-labelledby="ob-title"]', { timeout: 10_000 });
  await page.getByRole("button", { name: "Let's set it up" }).click();
  await page.getByRole("button", { name: "Back" }).click();
  await page.getByRole("button", { name: "Let's set it up" }).waitFor({ timeout: 5_000 });
  await page.getByRole("button", { name: "Skip intro" }).click();
  if (await page.locator(".banner.sample").count()) fail("sample banner still shown after starting fresh");
  if (!process.exitCode) console.log("e2e passed");
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await browser?.close();
  server.kill();
}
