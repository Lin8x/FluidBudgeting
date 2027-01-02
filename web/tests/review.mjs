// "Review" on Home must open the account type sheet with the accounts filled in.
// Two accounts arrive from a pretend SimpleFIN bank, so they have no confirmed type.
//   npm run build && node tests/review.mjs
import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const webDir = fileURLToPath(new URL("..", import.meta.url));
const port = 4197;
const server = spawn("node_modules/.bin/vite", ["preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { stdio: "ignore", cwd: webDir });
const fail = (m) => { console.error("FAIL:", m); process.exitCode = 1; };
const now = Math.floor(Date.now() / 1000);
const bank = {
  errors: [],
  accounts: ["Northside Checking", "Rainy Day Savings"].map((name, i) => ({ org: { name: "Northside Bank" }, id: `acc-${i}`, name, currency: "USD", balance: `${1200 + i * 3000}.00`, "balance-date": now, transactions: [] })),
};
const cors = { "access-control-allow-origin": "*", "access-control-allow-headers": "*", "access-control-allow-methods": "*" };
let browser;
try {
  for (let i = 0; i < 60; i++) {
    if (await fetch(`http://127.0.0.1:${port}/`).then((r) => r.ok, () => false)) break;
    await sleep(500);
  }
  browser = await chromium.launch({ channel: process.env.FB_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
  const ctx = await browser.newContext({ serviceWorkers: "block" });
  const page = await ctx.newPage();
  page.setDefaultTimeout(8_000);
  page.on("pageerror", (e) => fail("page error: " + e.message));
  // Nothing leaves this machine: prices and news are off, the bank is made up.
  await ctx.route((u) => u.hostname !== "127.0.0.1", (r) => r.abort());
  await ctx.route(/bank\.example/, (r) =>
    r.fulfill({ status: 200, headers: cors, body: r.request().url().includes("/claim/") ? "https://user:pass@bank.example/simplefin" : JSON.stringify(bank) }));
  await page.goto(`http://127.0.0.1:${port}/`);
  await page.fill("#pass", "correct horse battery");
  await page.fill("#pass2", "correct horse battery");
  await page.check(".kinds input[type=radio] >> nth=1");
  await page.click("button.primary.big");
  await page.waitForSelector("[data-nw]", { timeout: 30_000 });
  await page.getByRole("button", { name: "Skip intro" }).click();
  await page.waitForSelector('[aria-labelledby="ob-title"]', { state: "detached" });
  await sleep(500);

  await page.keyboard.press("Control+,");
  await page.getByRole("button", { name: "Bank connections", exact: true }).click();
  const token = Buffer.from("https://bank.example/claim/abc").toString("base64");
  const form = page.locator("form").filter({ has: page.getByPlaceholder(/token/i) }).first();
  await form.locator("input").fill(token);
  await form.locator("button").last().click();
  await page.locator("section").filter({ hasText: "Automatic bank sync" }).getByRole("button", { name: "Sync now" }).click();
  await page.getByText(/last sync/i).first().waitFor();
  const review = page.locator(".moves").getByRole("button", { name: "Review", exact: true });
  await page.keyboard.press("Control+1");
  await review.click();
  const sheet = page.locator("dialog[open]");
  await sheet.waitFor();
  await sleep(300);
  const rows = await sheet.locator(".rv").count();
  const label = (await sheet.locator(".btn.primary").textContent()).trim();
  if (process.env.SHOT) await page.screenshot({ path: process.env.SHOT, scale: "device" });
  if (rows !== bank.accounts.length) fail(`the review sheet shows ${rows} of ${bank.accounts.length} accounts (button: "${label}")`);
  await sheet.locator(".btn.primary").click();
  await sheet.waitFor({ state: "hidden", timeout: 5_000 }).catch(() => fail(`"${label}" did nothing`));
  if (!process.exitCode) {
    await page.keyboard.press("Control+1");
    await page.waitForSelector("[data-nw]");
    await sleep(300);
    if (await review.count()) fail("Home still asks to review after confirming");
  }
  if (!process.exitCode) console.log("review passed");
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await browser?.close();
  server.kill();
}
