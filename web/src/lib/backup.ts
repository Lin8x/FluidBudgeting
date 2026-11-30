// Backup destinations and schedules (run by the app; the Docker server runs its own).
// Supported directly from every app: S3 and S3-compatible storage, WebDAV (Nextcloud),
// and plain HTTP(S) PUT/POST. FTP/FTPS, SFTP, SMB, Google Drive, OneDrive and Dropbox go
// through your FluidBudgeting server, which hands them to rclone.
import { call } from "./core";
import { http } from "./platform";
import { ui } from "./state.svelte";

export type TargetType = "s3" | "webdav" | "http" | "server";

export interface Target {
  id: string;
  name: string;
  type: TargetType;
  preset?: string;
  url: string;
  bucket?: string;
  region?: string;
  access_key?: string;
  secret?: string;
  username?: string;
  password?: string;
  method?: "PUT" | "POST";
  headers?: Record<string, string>;
  /** rclone remote name configured on the server (for type "server"). */
  remote?: string;
  path?: string;
  schedule: { every: "minutes" | "hours" | "days" | "weeks" | "months" | "cron"; n?: number; hour?: number; minute?: number; weekday?: number; day?: number; expr?: string };
  retention: { keep_last?: number; daily?: number; weekly?: number; monthly?: number };
  wifi_only?: boolean;
  charging_only?: boolean;
  last_ok?: number;
  last_try?: number;
  failures?: number;
  last_error?: string;
  enabled: boolean;
}

export const PRESETS: Record<string, Partial<Target>> = {
  "aws": { type: "s3", url: "https://s3.{region}.amazonaws.com", region: "us-east-1" },
  "backblaze": { type: "s3", url: "https://s3.{region}.backblazeb2.com", region: "us-west-004" },
  "r2": { type: "s3", url: "https://{account}.r2.cloudflarestorage.com", region: "auto" },
  "wasabi": { type: "s3", url: "https://s3.{region}.wasabisys.com", region: "us-east-1" },
  "minio": { type: "s3", url: "https://minio.example.com", region: "us-east-1" },
  "nextcloud": { type: "webdav", url: "https://cloud.example.com/remote.php/dav/files/USERNAME/FluidBudgeting" },
  "webdav": { type: "webdav", url: "https://" },
  "http": { type: "http", url: "https://", method: "PUT" },
  "sftp": { type: "server", remote: "sftp" },
  "ftp": { type: "server", remote: "ftp" },
  "smb": { type: "server", remote: "smb" },
  "gdrive": { type: "server", remote: "gdrive" },
  "onedrive": { type: "server", remote: "onedrive" },
  "dropbox": { type: "server", remote: "dropbox" },
};

export function fileName(d = new Date()): string {
  return `fluidbudgeting-${d.toISOString().replace(/[:]/g, "-").slice(0, 19)}Z.fbbackup`;
}

const enc = new TextEncoder();
const hex = (b: ArrayBuffer) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, "0")).join("");
async function sha256(data: Uint8Array | string): Promise<string> {
  return hex(await crypto.subtle.digest("SHA-256", typeof data === "string" ? enc.encode(data) : (data as BufferSource)));
}
async function hmac(key: ArrayBuffer | Uint8Array, msg: string): Promise<ArrayBuffer> {
  const k = await crypto.subtle.importKey("raw", key as BufferSource, { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  return crypto.subtle.sign("HMAC", k, enc.encode(msg));
}

/** AWS Signature V4 for a single S3 request (path-style URLs work with every S3 clone). */
async function s3(t: Target, method: string, key: string, body?: Uint8Array, query = ""): Promise<Response> {
  const base = t.url.replace("{region}", t.region ?? "us-east-1").replace(/\/$/, "");
  const url = new URL(`${base}/${t.bucket}/${key}`.replace(/\/+$/, key ? "" : "/"));
  if (query) url.search = query;
  const now = new Date();
  const amzDate = now.toISOString().replace(/[:-]|\.\d{3}/g, "");
  const date = amzDate.slice(0, 8);
  const payloadHash = await sha256(body ?? "");
  const headers: Record<string, string> = { host: url.host, "x-amz-content-sha256": payloadHash, "x-amz-date": amzDate };
  const signed = Object.keys(headers).sort();
  const canonQuery = [...url.searchParams.entries()].sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, v]) => `${encodeURIComponent(k)}=${encodeURIComponent(v)}`).join("&");
  const canon = [method, url.pathname.split("/").map(encodeURIComponent).join("/"), canonQuery, signed.map((h) => `${h}:${headers[h]}\n`).join(""), signed.join(";"), payloadHash].join("\n");
  const scope = `${date}/${t.region}/s3/aws4_request`;
  const sts = ["AWS4-HMAC-SHA256", amzDate, scope, await sha256(canon)].join("\n");
  let k = await hmac(enc.encode("AWS4" + t.secret), date);
  for (const p of [t.region!, "s3", "aws4_request"]) k = await hmac(k, p);
  const sig = hex(await hmac(k, sts));
  const { host: _h, ...send } = headers;
  return fetch(url, { method, body: body as BodyInit | undefined, headers: { ...send, authorization: `AWS4-HMAC-SHA256 Credential=${t.access_key}/${scope}, SignedHeaders=${signed.join(";")}, Signature=${sig}` } });
}

function basic(u?: string, p?: string): Record<string, string> {
  return u ? { authorization: "Basic " + btoa(`${u}:${p ?? ""}`) } : {};
}

async function serverApi(path: string, init: RequestInit): Promise<Response> {
  const base = String(ui.settings.sync_server ?? "").replace(/\/$/, "");
  if (!base) throw new Error("Connect a FluidBudgeting server in Settings → Sync to use this destination.");
  return fetch(base + path, { ...init, headers: { authorization: `Bearer ${ui.settings.sync_token ?? ""}`, ...(init.headers ?? {}) } });
}

export async function upload(t: Target, name: string, data: Uint8Array): Promise<void> {
  const dir = (t.path ?? "").replace(/^\/|\/$/g, "");
  const key = dir ? `${dir}/${name}` : name;
  let r: Response;
  switch (t.type) {
    case "s3":
      r = await s3(t, "PUT", key, data);
      break;
    case "webdav":
      r = await fetch(`${t.url.replace(/\/$/, "")}/${key}`, { method: "PUT", body: data as BodyInit, headers: basic(t.username, t.password) });
      break;
    case "http":
      r = await fetch(t.url.replace("{name}", encodeURIComponent(name)), { method: t.method ?? "PUT", body: data as BodyInit, headers: { "content-type": "application/octet-stream", ...basic(t.username, t.password), ...(t.headers ?? {}) } });
      break;
    case "server":
      r = await serverApi(`/v1/backup/${encodeURIComponent(t.remote ?? "")}/${encodeURIComponent(key)}`, { method: "PUT", body: data as BodyInit });
      break;
  }
  if (!r.ok) throw new Error(`${t.name}: upload failed (${r.status})`);
}

/** File names currently at the destination (for retention). */
export async function listRemote(t: Target): Promise<string[]> {
  const dir = (t.path ?? "").replace(/^\/|\/$/g, "");
  if (t.type === "s3") {
    const r = await s3(t, "GET", "", undefined, `list-type=2&prefix=${encodeURIComponent(dir ? dir + "/" : "")}`);
    const xml = await r.text();
    return [...xml.matchAll(/<Key>([^<]+)<\/Key>/g)].map((m) => m[1].split("/").pop()!).filter((n) => n.endsWith(".fbbackup"));
  }
  if (t.type === "webdav") {
    const r = await fetch(t.url.replace(/\/$/, "") + "/" + (dir ? dir + "/" : ""), { method: "PROPFIND", headers: { depth: "1", ...basic(t.username, t.password) } });
    const xml = await r.text();
    return [...xml.matchAll(/<(?:\w+:)?href>([^<]+)<\/(?:\w+:)?href>/g)].map((m) => decodeURIComponent(m[1]).split("/").pop()!).filter((n) => n.endsWith(".fbbackup"));
  }
  if (t.type === "server") {
    const r = await serverApi(`/v1/backup/${encodeURIComponent(t.remote ?? "")}/?prefix=${encodeURIComponent(dir)}`, { method: "GET" });
    return r.ok ? ((await r.json()) as string[]) : [];
  }
  return [];
}

async function removeRemote(t: Target, name: string): Promise<void> {
  const dir = (t.path ?? "").replace(/^\/|\/$/g, "");
  const key = dir ? `${dir}/${name}` : name;
  if (t.type === "s3") await s3(t, "DELETE", key);
  else if (t.type === "webdav") await fetch(`${t.url.replace(/\/$/, "")}/${key}`, { method: "DELETE", headers: basic(t.username, t.password) });
  else if (t.type === "server") await serverApi(`/v1/backup/${encodeURIComponent(t.remote ?? "")}/${encodeURIComponent(key)}`, { method: "DELETE" });
}

/** Write a small test file and delete it again. */
export async function testConnection(t: Target): Promise<void> {
  const name = `.fluidbudgeting-test-${Date.now()}.fbbackup`;
  await upload(t, name, enc.encode("FluidBudgeting connection test"));
  await removeRemote(t, name).catch(() => {});
}

export async function makeArchive(): Promise<Uint8Array> {
  const pass = ui.settings.backup_pass as string | undefined;
  const { data } = await call<{ data: string }>("backup_create", { passphrase: pass || null });
  return Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
}

function stamp(name: string): string {
  // fluidbudgeting-2026-11-30T10-00-00Z.fbbackup -> 2026-11-30T10-00-00
  return name.replace(/^.*?(\d{4}-\d{2}-\d{2}T[\d-]+).*$/, "$1");
}

/** Which of `names` to delete under the retention rules. Mirrors the core's rules. */
export function prune(names: string[], r: Target["retention"]): string[] {
  const sorted = [...names].sort((a, b) => stamp(b).localeCompare(stamp(a)));
  const keep = new Set<string>();
  if (r.keep_last) sorted.slice(0, r.keep_last).forEach((n) => keep.add(n));
  const pick = (n: number | undefined, key: (s: string) => string) => {
    if (!n) return;
    const seen = new Set<string>();
    for (const x of sorted) {
      if (seen.size >= n) break;
      const k = key(stamp(x));
      if (!seen.has(k)) {
        seen.add(k);
        keep.add(x);
      }
    }
  };
  pick(r.daily, (s) => s.slice(0, 10));
  pick(r.weekly, (s) => {
    const d = new Date(s.slice(0, 10) + "T00:00:00Z");
    d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
    return d.toISOString().slice(0, 10);
  });
  pick(r.monthly, (s) => s.slice(0, 7));
  if (!r.keep_last && !r.daily && !r.weekly && !r.monthly) return [];
  return sorted.filter((n) => !keep.has(n));
}

const MIN = 60_000;
/** Next due time. Mirrors fluidbudgeting_core::schedule for the common cases. */
export function nextDue(t: Target): number {
  const s = t.schedule;
  const last = t.last_ok ?? 0;
  const n = Math.max(1, s.n ?? 1);
  const at = (d: Date) => {
    d.setHours(s.hour ?? 3, s.minute ?? 0, 0, 0);
    return d;
  };
  switch (s.every) {
    case "minutes": return last + n * MIN;
    case "hours": return last + n * 60 * MIN;
    case "days": { if (!last) return at(new Date()).getTime(); const d = at(new Date(last)); d.setDate(d.getDate() + n); return d.getTime(); }
    case "weeks": { const d = at(new Date(last || Date.now())); d.setDate(d.getDate() + (last ? 7 * (n - 1) + 1 : 0)); while ((d.getDay() + 6) % 7 !== (s.weekday ?? 6) || d.getTime() <= last) d.setDate(d.getDate() + 1); return d.getTime(); }
    case "months": { const d = at(new Date(last || Date.now())); if (last) d.setMonth(d.getMonth() + n, 1); d.setDate(Math.min(s.day ?? 1, new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate())); return d.getTime(); }
    case "cron": return last + 60 * MIN; // the server evaluates full cron; apps approximate hourly
  }
}

function retryDelay(f: number): number {
  return Math.min(MIN << Math.min(f, 9), 6 * 60 * MIN);
}

/** Run every destination that's due (including runs missed while the app was closed). */
export async function runDue(onFail: (t: Target, e: string) => void): Promise<void> {
  const targets: Target[] = ui.settings.backup_targets ?? [];
  if (!targets.length) return;
  let changed = false;
  let archive: Uint8Array | undefined;
  for (const t of targets) {
    if (!t.enabled) continue;
    const due = nextDue(t) <= Date.now();
    const retryOk = !t.failures || Date.now() - (t.last_try ?? 0) >= retryDelay(t.failures);
    if (!due || !retryOk) continue;
    t.last_try = Date.now();
    changed = true;
    try {
      archive ??= await makeArchive();
      await upload(t, fileName(), archive);
      t.last_ok = Date.now();
      t.failures = 0;
      t.last_error = "";
      const del = prune(await listRemote(t).catch(() => []), t.retention);
      for (const d of del) await removeRemote(t, d).catch(() => {});
    } catch (e: any) {
      t.failures = (t.failures ?? 0) + 1;
      t.last_error = String(e?.message ?? e);
      if (t.failures >= 3) onFail(t, t.last_error);
    }
  }
  if (changed) await call("set_setting", { key: "backup_targets", value: targets });
}

export { http };
