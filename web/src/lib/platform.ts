// Platform layer: the only place that knows whether we run in a browser (PWA, Docker
// web app) or inside the Tauri shell (Windows, macOS, Linux, Android). Everything else
// in the UI is shared.

export type Kind = "web" | "desktop" | "android";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export const isTauri = typeof window !== "undefined" && !!window.__TAURI_INTERNALS__;
export const isAndroid = /Android/i.test(navigator.userAgent);
export const isIOS = /iPhone|iPad|iPod/i.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
export const isMac = /Mac/i.test(navigator.platform);
export const kind: Kind = isTauri ? (isAndroid ? "android" : "desktop") : "web";

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

// ---------- storage ----------
// Browser: IndexedDB. Tauri: files in the app's private data folder (see src-tauri).

const DB = "fluidbudgeting";
function idb(): Promise<IDBDatabase> {
  return new Promise((res, rej) => {
    const r = indexedDB.open(DB, 1);
    r.onupgradeneeded = () => r.result.createObjectStore("kv");
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}
async function idbGet<T>(k: string): Promise<T | undefined> {
  const db = await idb();
  return new Promise((res, rej) => {
    const r = db.transaction("kv").objectStore("kv").get(k);
    r.onsuccess = () => res(r.result as T);
    r.onerror = () => rej(r.error);
  });
}
async function idbPut(k: string, v: unknown): Promise<void> {
  const db = await idb();
  return new Promise((res, rej) => {
    const tx = db.transaction("kv", "readwrite");
    if (v === undefined) tx.objectStore("kv").delete(k);
    else tx.objectStore("kv").put(v, k);
    tx.oncomplete = () => res();
    tx.onerror = () => rej(tx.error);
  });
}

export const storage = {
  async loadVault(): Promise<Uint8Array | undefined> {
    if (isTauri) {
      const b = await invoke<number[] | null>("load_file", { name: "vault.fbv" });
      return b ? new Uint8Array(b) : undefined;
    }
    return idbGet<Uint8Array>("vault");
  },
  async saveVault(b: Uint8Array | undefined): Promise<void> {
    if (isTauri) return invoke("save_file", { name: "vault.fbv", data: b ? Array.from(b) : null });
    // Ask the browser not to evict our data.
    navigator.storage?.persist?.();
    return idbPut("vault", b);
  },
  async loadText(name: string): Promise<string | undefined> {
    if (isTauri) {
      const b = await invoke<number[] | null>("load_file", { name });
      return b ? new TextDecoder().decode(new Uint8Array(b)) : undefined;
    }
    return idbGet<string>(name);
  },
  async saveText(name: string, s: string | undefined): Promise<void> {
    if (isTauri) return invoke("save_file", { name, data: s === undefined ? null : Array.from(new TextEncoder().encode(s)) });
    return idbPut(name, s);
  },
};

// ---------- network ----------
// Bank sync and price quotes go straight out from native apps. Browsers block those
// cross-site calls (CORS), so the web app sends them through your own sync server's
// small, allow-listed relay.

export interface HttpReq {
  url: string;
  method?: string;
  headers?: Record<string, string>;
  body?: string;
}
export interface HttpRes {
  status: number;
  body: string;
}

export async function http(req: HttpReq, relay?: string, relayToken = ""): Promise<HttpRes> {
  if (isTauri) return invoke<HttpRes>("http_request", { req });
  try {
    const r = await fetch(req.url, { method: req.method ?? "GET", headers: req.headers, body: req.body, signal: AbortSignal.timeout(20_000) });
    return { status: r.status, body: await r.text() };
  } catch (e) {
    if (!relay) throw new Error("This service can't be reached from a browser. Connect a FluidBudgeting server in Settings → Sync, or use the desktop or mobile app.");
    const r = await fetch(relay.replace(/\/$/, "") + "/v1/relay", { method: "POST", headers: { "content-type": "application/json", authorization: `Bearer ${relayToken}` }, body: JSON.stringify(req), signal: AbortSignal.timeout(60_000) });
    if (!r.ok) throw new Error(`Relay error ${r.status}`);
    return r.json();
  }
}

// ---------- opening other apps ----------
// Bank and broker websites use universal links (iOS) and app links (Android): the
// link opens their app when it's installed, and the website otherwise.

export async function openExternal(url: string): Promise<void> {
  if (!/^https:\/\//.test(url)) throw new Error("Only https:// links can be opened");
  if (isTauri) {
    try {
      // The shell tries several launchers on Linux (see open_link in src-tauri).
      await invoke("open_link", { url });
    } catch {
      // No browser would open: hand the link over instead of a cryptic launcher error.
      const copied = await copyText(url);
      const [{ toast }, { t }] = await Promise.all([import("./state.svelte"), import("./i18n")]);
      toast(t(copied ? "link.copied" : "link.failed", { url }), copied ? "info" : "error");
    }
    return;
  }
  window.open(url, "_blank", "noopener,noreferrer");
}

/** Copy text to the clipboard; true when it worked. */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // Older webviews: the selection-based copy still works inside a click.
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.setAttribute("readonly", "");
    ta.style.cssText = "position:fixed;opacity:0;pointer-events:none";
    document.body.appendChild(ta);
    ta.select();
    let ok = false;
    try {
      ok = document.execCommand("copy");
    } catch {}
    ta.remove();
    return ok;
  }
}

/** In the desktop and Android apps, send clicks on outside https links (including ones in
 *  translated text) through openExternal, so they open in the browser with the same fallbacks. */
export function captureExternalLinks(): () => void {
  if (!isTauri) return () => {};
  const onClick = (e: MouseEvent) => {
    if (e.defaultPrevented || e.button !== 0) return;
    const a = (e.target as Element | null)?.closest?.("a[href]") as HTMLAnchorElement | null;
    if (!a || !/^https:\/\//.test(a.href) || a.origin === location.origin) return;
    e.preventDefault();
    openExternal(a.href);
  };
  document.addEventListener("click", onClick);
  return () => document.removeEventListener("click", onClick);
}

// ---------- notifications ----------

export async function notify(title: string, body: string): Promise<void> {
  if (isTauri) {
    const n = await import("@tauri-apps/plugin-notification");
    if (!(await n.isPermissionGranted()) && (await n.requestPermission()) !== "granted") return;
    n.sendNotification({ title, body });
    return;
  }
  if (!("Notification" in window)) return;
  if (Notification.permission === "default") await Notification.requestPermission();
  if (Notification.permission !== "granted") return;
  const reg = await navigator.serviceWorker?.getRegistration();
  if (reg) reg.showNotification(title, { body, icon: "./icons/icon-192.png", tag: "fluidbudgeting" });
  else new Notification(title, { body });
}

// ---------- biometrics ----------
// Phones: the Tauri biometric plugin gates a key kept in the Android Keystore.
// Browsers and desktop: a passkey with the WebAuthn PRF extension derives a key that
// wraps the unlock token (Touch ID, Windows Hello, or a phone).

/** What this device calls its biometric unlock, for buttons and prompts. */
export function biometricName(): string {
  const ua = navigator.userAgent;
  if (isAndroid) return "fingerprint or face unlock";
  if (/iPhone|iPad/i.test(ua)) return "Face ID or Touch ID";
  if (/Mac/i.test(ua)) return "Touch ID";
  if (/Windows/i.test(ua)) return "Windows Hello";
  return "your fingerprint or face";
}

export async function biometricAvailable(): Promise<boolean> {
  if (isTauri && isAndroid) {
    try {
      const b = await import("@tauri-apps/plugin-biometric");
      return (await b.checkStatus()).isAvailable;
    } catch {
      return false;
    }
  }
  return !!window.PublicKeyCredential && (await PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable?.().catch(() => false));
}

const PRF_SALT = new TextEncoder().encode("FluidBudgeting unlock v1");
const enc = (b: ArrayBuffer | Uint8Array) => btoa(String.fromCharCode(...new Uint8Array(b as ArrayBuffer)));
const dec = (s: string) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));

async function prfKey(credId?: string): Promise<{ key: CryptoKey; credId: string }> {
  let id = credId;
  if (!id) {
    const cred = (await navigator.credentials.create({
      publicKey: {
        rp: { name: "FluidBudgeting" },
        user: { id: crypto.getRandomValues(new Uint8Array(16)), name: "FluidBudgeting", displayName: "FluidBudgeting" },
        challenge: crypto.getRandomValues(new Uint8Array(32)),
        pubKeyCredParams: [{ type: "public-key", alg: -7 }, { type: "public-key", alg: -257 }],
        authenticatorSelection: { userVerification: "required", residentKey: "preferred" },
        extensions: { prf: {} } as any,
      },
    })) as PublicKeyCredential;
    id = enc(cred.rawId);
  }
  const a = (await navigator.credentials.get({
    publicKey: {
      challenge: crypto.getRandomValues(new Uint8Array(32)),
      allowCredentials: [{ type: "public-key", id: dec(id) }],
      userVerification: "required",
      extensions: { prf: { eval: { first: PRF_SALT } } } as any,
    },
  })) as PublicKeyCredential;
  const out = (a.getClientExtensionResults() as any).prf?.results?.first as ArrayBuffer | undefined;
  if (!out) throw new Error("This device's passkeys can't unlock apps yet (no PRF support).");
  const key = await crypto.subtle.importKey("raw", out, "AES-GCM", false, ["encrypt", "decrypt"]);
  return { key, credId: id };
}

/** Protect the unlock token with biometrics. Returns what to store (never the token itself). */
export async function biometricEnroll(token: string): Promise<string> {
  if (isTauri && isAndroid) {
    const b = await import("@tauri-apps/plugin-biometric");
    await b.authenticate("Turn on fingerprint or face unlock", { allowDeviceCredential: false });
    await invoke("plugin:fbnative|keystore_put", { value: token });
    return JSON.stringify({ t: "keystore" });
  }
  const { key, credId } = await prfKey();
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const c = await crypto.subtle.encrypt({ name: "AES-GCM", iv }, key, new TextEncoder().encode(token));
  return JSON.stringify({ t: "prf", id: credId, iv: enc(iv), c: enc(c) });
}

export async function biometricUnlock(stored: string): Promise<string> {
  const s = JSON.parse(stored);
  if (s.t === "keystore") {
    const b = await import("@tauri-apps/plugin-biometric");
    await b.authenticate("Unlock FluidBudgeting", { allowDeviceCredential: false });
    return invoke<string>("plugin:fbnative|keystore_get");
  }
  const { key } = await prfKey(s.id);
  const p = await crypto.subtle.decrypt({ name: "AES-GCM", iv: dec(s.iv) }, key, dec(s.c));
  return new TextDecoder().decode(p);
}

// ---------- privacy screen ----------
// Hide everything when the app loses focus (app switcher, screen sharing pickers).
// Android also sets FLAG_SECURE natively, which blocks screenshots and recordings.

export function onPrivacyChange(cb: (hidden: boolean) => void): () => void {
  const vis = () => cb(document.visibilityState !== "visible");
  const blur = () => cb(true);
  const focus = () => cb(false);
  document.addEventListener("visibilitychange", vis);
  window.addEventListener("blur", blur);
  window.addEventListener("focus", focus);
  return () => {
    document.removeEventListener("visibilitychange", vis);
    window.removeEventListener("blur", blur);
    window.removeEventListener("focus", focus);
  };
}

// ---------- files ----------

export function download(name: string, data: BlobPart, type = "application/octet-stream"): void {
  const url = URL.createObjectURL(new Blob([data], { type }));
  const a = Object.assign(document.createElement("a"), { href: url, download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 5000);
}

export function pickFile(accept: string): Promise<File | undefined> {
  return new Promise((res) => {
    const i = Object.assign(document.createElement("input"), { type: "file", accept });
    i.onchange = () => res(i.files?.[0]);
    i.click();
  });
}
