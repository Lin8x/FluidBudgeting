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
  await page.goto(`http://localhost:${port}/`); // passkeys need a name, not an IP address

  const REAL = "correct horse battery";
  const DECOY = "1234-decoy";
  await page.fill("#pass", REAL);
  await page.fill("#pass2", REAL);
  await page.check(".kinds input[type=radio] >> nth=1");
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  // A new vault opens the intro; check it renders, then skip it.
  await page.waitForSelector('[aria-labelledby="ob-title"]', { timeout: 10_000 });
  await page.getByRole("button", { name: "Skip intro" }).click();
  const realNet = (await page.textContent("[data-nw]")).trim();
  console.log("real net worth:", realNet);

  // Hide amounts from Home, then tap the dots to show them again (without leaving Home).
  await page.click(".vh .eye");
  if (!(await page.textContent("[data-nw]")).includes("•")) fail("hide amounts didn't mask net worth");
  const nwBox = await page.locator(".glance .gv >> nth=0").boundingBox();
  await page.mouse.click(nwBox.x + 6, nwBox.y + nwBox.height / 2);
  await sleep(300);
  if (!(await page.isVisible(".vh .eye"))) fail("tapping masked dots navigated away");
  if ((await page.textContent("[data-nw]")).trim() !== realNet) fail("tapping masked dots didn't show amounts");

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

  // From here on the browser has a (virtual) fingerprint reader. The app offers it after the
  // real passphrase, but never inside the decoy: accepting there would tie it to the decoy.
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("WebAuthn.enable");
  await cdp.send("WebAuthn.addVirtualAuthenticator", { options: { protocol: "ctap2", ctap2Version: "ctap2_1", transport: "internal", hasResidentKey: true, hasUserVerification: true, hasPrf: true, isUserVerified: true, automaticPresenceSimulation: true } });
  await page.evaluate(() => localStorage.removeItem("fb.bioAsked")); // skipping the intro counts as "not now"

  await page.fill("#pass", DECOY);
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  const decoyNet = (await page.textContent("[data-nw]")).trim();
  console.log("decoy net worth:", decoyNet);
  if (decoyNet === realNet) fail("decoy shows the real numbers");
  await sleep(1000);
  if (await page.isVisible("#bio-title")) fail("the decoy offered fingerprint unlock");

  await page.keyboard.press("Control+l");
  await page.reload();
  await page.waitForSelector("#pass");
  await page.fill("#pass", REAL);
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 });
  const again = (await page.textContent("[data-nw]")).trim();
  if (again !== realNet) fail(`real data changed after reload: ${again} vs ${realNet}`);

  // Turn fingerprint unlock on, change the passphrase, and unlock with the fingerprint.
  await page.waitForSelector("#bio-title", { timeout: 10_000 });
  await page.click(".scrim .primary");
  await page.waitForSelector("#bio-title", { state: "detached", timeout: 10_000 });
  await page.keyboard.press("Control+,");
  await page.getByRole("button", { name: "Security and privacy" }).click();
  await page.fill('input[aria-label="Current passphrase"]', REAL);
  await page.fill('input[aria-label="New passphrase"]', "another long phrase");
  await page.fill('form:has(input[aria-label="Current passphrase"]) input >> nth=2', "another long phrase");
  await page.locator("form", { has: page.locator('input[aria-label="Current passphrase"]') }).locator("button").last().click();
  await sleep(2000);
  await page.keyboard.press("Control+l");
  await page.waitForSelector("[data-nw]", { timeout: 60_000 }); // the lock screen asks for the fingerprint by itself
  if ((await page.textContent("[data-nw]")).trim() !== realNet) fail("fingerprint didn't open the real budget");
  if (!process.exitCode) console.log("e2e passed");
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await browser?.close();
  server.kill();
}
