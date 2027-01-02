// Everything that runs on its own: bank sync (SimpleFIN), investment prices, device
// sync, net worth snapshots and budget alerts.
import { call, onWrite } from "./core";
import { http, notify } from "./platform";
import { refresh, toast, ui } from "./state.svelte";
import { t } from "./i18n";
import { runDue } from "./backup";

const HOUR = 3_600_000;

function relay(): string | undefined {
  return ui.settings.sync_server || undefined;
}
const tok = () => ui.settings.sync_token ?? "";

/** Native commands reject with a plain string, everything else with an Error. */
export function errText(e: unknown): string {
  return (e as Error)?.message || String(e);
}

export interface SyncOutcome {
  /** What the bank or broker needs you to fix. The rest of the data still came through. */
  errors: string[];
}

/** Keep a failed sync visible in Settings until one works; toasts are gone in seconds. */
async function recorded<T>(key: "bank" | "brokers", f: () => Promise<T>): Promise<T> {
  await call("set_setting", { key: `${key}_tried_at`, value: Date.now() });
  try {
    return await f();
  } catch (e) {
    // Locking mid-sync ends it too; that isn't a problem with the bank.
    if (!ui.locked) await call("set_setting", { key: `${key}_errors`, value: [errText(e)] });
    throw e;
  }
}

export async function connectSimplefin(setupToken: string): Promise<SyncOutcome> {
  const { url } = await call<{ url: string }>("simplefin_claim_url", { token: setupToken });
  const r = await http({ url, method: "POST", headers: { "content-length": "0" }, body: "" }, relay(), tok());
  if (r.status !== 200) throw new Error(r.status === 403 ? t("sf.tokenUsed") : `SimpleFIN error ${r.status}`);
  await call("simplefin_connect", { access_url: r.body.trim() });
  return syncBanks();
}

export function syncBanks(): Promise<SyncOutcome> {
  return recorded("bank", fetchBanks);
}

async function fetchBanks(): Promise<SyncOutcome> {
  const req = await call<{ url: string; auth: string }>("simplefin_request");
  const r = await http({ url: req.url, headers: { authorization: req.auth } }, relay(), tok());
  if (r.status === 403) throw new Error(t("sf.revoked"));
  if (r.status === 402) throw new Error(t("sf.unpaid"));
  if (r.status !== 200) throw new Error(`SimpleFIN error ${r.status}`);
  const res = await call<SyncOutcome>("simplefin_apply", { body: r.body });
  await call("set_setting", { key: "bank_synced_at", value: Date.now() });
  return res;
}

// ---------- brokerages (SnapTrade Personal key, read-only) ----------

async function snap(method: string, path: string, body?: unknown): Promise<string> {
  const req = await call<{ method: string; url: string; headers: Record<string, string>; body?: string }>("snaptrade_sign", { method, path, body: body ?? null });
  const r = await http({ url: req.url, method: req.method, headers: req.headers, body: req.body ?? undefined }, relay(), tok());
  if (r.status === 401 || r.status === 403) throw new Error(t("st.rejected"));
  if (r.status === 429) throw new Error(t("st.rateLimited"));
  if (r.status < 200 || r.status >= 300) throw new Error(`SnapTrade error ${r.status}`);
  return r.body;
}

export async function connectSnaptrade(clientId: string, consumerKey: string): Promise<void> {
  await call("snaptrade_connect", { client_id: clientId, consumer_key: consumerKey });
  try {
    await syncBrokers();
  } catch (e) {
    await call("snaptrade_disconnect");
    throw e;
  }
}

/** The SnapTrade page where you link Robinhood, Fidelity and others (expires in 5 minutes).
 *  With a connection id it repairs that connection, which keeps its accounts. */
export async function snaptradePortal(reconnect?: string): Promise<string> {
  const body = JSON.parse(await snap("POST", "/api/v1/snapTrade/login", reconnect ? { reconnect } : undefined));
  if (!body.redirectURI) throw new Error(t("st.noPortal"));
  return body.redirectURI as string;
}

export function syncBrokers(): Promise<SyncOutcome> {
  return recorded("brokers", fetchBrokers);
}

async function fetchBrokers(): Promise<SyncOutcome> {
  const accounts = await snap("GET", "/api/v1/accounts");
  const list: any[] = (() => {
    const v = JSON.parse(accounts);
    return Array.isArray(v) ? v : (v.results ?? []);
  })();
  const positions: Record<string, string | null> = {};
  let failed = "";
  for (const a of list) {
    if (!a?.id) continue;
    positions[a.id] = await snap("GET", `/api/v1/accounts/${a.id}/positions/all`).catch((e) => ((failed = errText(e)), null));
  }
  const connections = await snap("GET", "/api/v1/authorizations").catch(() => "[]");
  const res = await call<{ broken: { id: string; name: string }[]; stale: string[] }>("snaptrade_apply", { accounts, positions, connections });
  const errors = res.stale.length ? [t("st.stale", { names: res.stale.join(", "), why: failed || t("st.badReply") })] : [];
  if (errors.length) await call("set_setting", { key: "brokers_errors", value: errors });
  return { errors: [...res.broken.map((b) => t("st.broken", { name: b.name })), ...errors] };
}

export async function refreshPrices(): Promise<number> {
  const reqs = await call<{ url: string; provider: string }[]>("price_requests");
  let n = 0;
  for (const q of reqs) {
    try {
      const r = await http({ url: q.url }, relay(), tok());
      if (r.status === 200) n += (await call<{ updated: number }>("price_apply", { provider: q.provider, body: r.body })).updated;
    } catch {
      /* one provider down shouldn't stop the other */
    }
  }
  await call("set_setting", { key: "prices_at", value: Date.now() });
  return n;
}

// ---------- headlines about what you own (opt-in; only ticker symbols are sent) ----------

let newsCache: { at: number; digest: any } | null = null;
export async function fetchNews(force = false): Promise<any> {
  if (!force && newsCache && Date.now() - newsCache.at < HOUR) return newsCache.digest;
  const reqs = await call<{ symbol: string; url: string }[]>("news_requests");
  const feeds = await Promise.all(
    reqs.map(async (q) => {
      try {
        const r = await http({ url: q.url }, relay(), tok());
        return r.status === 200 ? { symbol: q.symbol, body: r.body } : null;
      } catch {
        return null;
      }
    }),
  );
  const ok = feeds.filter(Boolean);
  if (!ok.length && reqs.length) throw new Error(t("news.failed"));
  const digest = await call("news_digest", { feeds: ok });
  newsCache = { at: Date.now(), digest };
  return digest;
}

// ---------- device sync (end-to-end encrypted) ----------

// The device token lives inside the encrypted vault, like everything else.
function deviceToken(): string {
  return ui.settings.sync_token ?? "";
}

async function api(path: string, init: RequestInit = {}): Promise<any> {
  const base = (ui.settings.sync_server as string).replace(/\/$/, "");
  const r = await fetch(base + path, {
    // Without a limit, one request cut off while the phone slept would block every later sync.
    signal: AbortSignal.timeout(60_000),
    ...init,
    headers: { "content-type": "application/json", authorization: `Bearer ${deviceToken()}`, ...(init.headers ?? {}) },
  });
  if (r.status === 401) throw new Error(t("sync.revoked"));
  if (!r.ok) throw new Error(`Sync server error ${r.status}`);
  return r.json();
}

export async function registerDevice(server: string, name: string, invite?: string): Promise<void> {
  const r = await fetch(server.replace(/\/$/, "") + "/v1/devices", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ name, invite: invite ?? "" }),
  });
  if (!r.ok) throw new Error((await r.text()) || `Server error ${r.status}`);
  const { token } = await r.json();
  await call("set_setting", { key: "sync_token", value: token });
  ui.settings = await call("settings");
}

let syncing: Promise<void> | undefined;
let pushTimer: ReturnType<typeof setTimeout> | undefined;
onWrite(() => {
  clearTimeout(pushTimer);
  pushTimer = setTimeout(() => !ui.locked && navigator.onLine && syncDevices().catch(() => {}), 1500);
});

/** One sync at a time; a second caller waits for the running one. */
export function syncDevices(): Promise<void> {
  syncing ??= syncOnce().finally(() => (syncing = undefined));
  return syncing;
}

async function syncOnce(): Promise<void> {
  if (!ui.settings.sync_server || !deviceToken()) return;
  const push = await call<{ batches: { id: string; data: string }[]; ops?: string[] }>("sync_push");
  if (push.batches.length) {
    await api("/v1/sync/push", { method: "POST", body: JSON.stringify({ batches: push.batches }) });
    await call("sync_ack", { ops: push.ops });
  }
  for (let i = 0; i < 50; i++) {
    const { cursor } = await call<{ cursor: number }>("sync_cursor");
    const pull = await api(`/v1/sync/pull?after=${cursor}`);
    if (!pull.batches.length) break;
    await call("sync_pull_apply", { batches: pull.batches, cursor: pull.cursor });
    if (!pull.more) break;
  }
  await call("set_setting", { key: "devices_synced_at", value: Date.now() });
}

// ---------- the automatic loop ----------

let timer: ReturnType<typeof setInterval> | undefined;
let running: Promise<string[]> | undefined;

/** Time to sync again? After a failed try, wait an hour: SimpleFIN turns off a connection that
 *  asks more than about 24 times a day. */
export function due(now: number, syncedAt = 0, triedAt = 0, every = 0): boolean {
  return now - syncedAt > every && now - triedAt > HOUR;
}

/** Sync whatever is due, or everything with `force`. Returns what went wrong. */
export async function runAuto(force = false): Promise<string[]> {
  if (running) {
    const errors = await running;
    if (!force) return errors;
  }
  running ??= autoOnce(force).finally(() => (running = undefined));
  return running;
}

async function autoOnce(force: boolean): Promise<string[]> {
  const errors: string[] = [];
  if (ui.locked) return errors;
  const attempt = async (f: () => Promise<SyncOutcome | void>) => {
    try {
      errors.push(...((await f())?.errors ?? []));
    } catch (e) {
      errors.push(errText(e));
    }
  };
  try {
    ui.settings = await call("settings");
    const s = ui.settings;
    const now = Date.now();
    if (navigator.onLine) {
      if (force || now - (s.devices_synced_at ?? 0) > 5 * 60_000) await attempt(syncDevices);
      if (s.simplefin_connected && (force || due(now, s.bank_synced_at, s.bank_tried_at, 4 * HOUR))) await attempt(syncBanks);
      if (s.snaptrade_connected && (force || due(now, s.brokers_synced_at, s.brokers_tried_at, 6 * HOUR))) await attempt(syncBrokers);
      if (s.auto_prices !== false && (force || now - (s.prices_at ?? 0) > HOUR)) await refreshPrices().catch(() => {});
    }
    if (ui.locked) return [];
    await call("snapshot");
    ui.settings = await call("settings");
    // Show the new numbers now; the steps below can wait on a permission prompt or a slow upload.
    refresh();
    if (errors.length) toast(errors[0], "error");
    budgetAlerts().catch(() => {});
    if (navigator.onLine) await runDue((tg, e) => notify(t("backup.failedTitle"), `${tg.name}: ${e}`)).catch(() => {});
    ui.settings = await call("settings");
    ui.lastAuto = Date.now();
    refresh();
  } catch (e) {
    if (!ui.locked) errors.push(errText(e));
  }
  return errors;
}

async function budgetAlerts(): Promise<void> {
  if (ui.settings.budget_alerts === false) return;
  const budgets = await call<any[]>("budgets");
  const month = new Date().toISOString().slice(0, 7);
  const sent: string[] = ui.settings.alerts_sent?.[month] ?? [];
  const fresh = budgets.filter((b) => b.over && !sent.includes(b.id));
  for (const b of fresh) await notify(t("alert.overTitle"), t("alert.overBody", { name: b.name }));
  if (fresh.length) await call("set_setting", { key: "alerts_sent", value: { [month]: [...sent, ...fresh.map((b) => b.id)] } });
}

export function startAuto(): void {
  stopAuto();
  runAuto();
  timer = setInterval(() => runAuto(), 15 * 60_000);
  window.addEventListener("online", onOnline);
  document.addEventListener("visibilitychange", onVisible);
}

export function stopAuto(): void {
  clearInterval(timer);
  window.removeEventListener("online", onOnline);
  document.removeEventListener("visibilitychange", onVisible);
}

function onOnline() {
  ui.online = true;
  // Only what's due: phones go on and offline many times a day.
  runAuto();
}

// Timers stop while a phone has the app in the background, so catch up when it comes back.
function onVisible() {
  if (document.visibilityState === "visible" && !ui.locked) runAuto();
}
