// In-app updates on every platform. Each install method updates its own way:
// - PWA / web: the service worker fetches the new version in the background.
// - Desktop direct downloads: the Tauri updater (minisign) plus the GPG-signed SHA256SUMS.
// - Package managers (Homebrew, winget, Scoop, Chocolatey, Snap, Flatpak, AUR, COPR, OBS, Nix):
//   run that manager's own update command; never touch files it owns.
// - Android APK: download, verify checksum + GPG signature, hand to the system installer.
//   F-Droid / Obtainium / Play installs hand off to that store.
import { isTauri, kind } from "./platform";
import { ui } from "./state.svelte";

export interface UpdateInfo {
  available: boolean;
  current: string;
  version?: string;
  notes?: string;
  date?: string;
  /** "verified" only after the checksum and the release-key signature both match. */
  verification?: "verified" | "failed" | "pending";
  method: string;
  /** For package-manager installs: the command that will run. */
  command?: string;
  error?: string;
}

export interface UpdatePrefs {
  interval: "daily" | "weekly" | "manual";
  mode: "notify" | "download";
  channel: "stable" | "beta";
  last_check_ms: number;
}

const KEY = "fb.updates";
export function prefs(): UpdatePrefs {
  return { interval: "daily", mode: "notify", channel: "stable", last_check_ms: 0, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
}
export function savePrefs(p: Partial<UpdatePrefs>): void {
  localStorage.setItem(KEY, JSON.stringify({ ...prefs(), ...p }));
}

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

// ---------- web ----------
let waiting: ServiceWorker | null = null;
let userAskedReload = false;

export function registerServiceWorker(): void {
  if (isTauri || !("serviceWorker" in navigator) || location.protocol === "http:" && location.hostname !== "localhost") return;
  navigator.serviceWorker.register("./sw.js").then((reg) => {
    const track = (w: ServiceWorker | null) => {
      w?.addEventListener("statechange", () => {
        if (w.state === "installed" && navigator.serviceWorker.controller) {
          waiting = w;
          ui.updateReady = true;
        }
      });
    };
    if (reg.waiting && navigator.serviceWorker.controller) {
      waiting = reg.waiting;
      ui.updateReady = true;
    }
    reg.addEventListener("updatefound", () => track(reg.installing));
    setInterval(() => reg.update(), 6 * 3_600_000);
  });
  // Reload only when the user chose "Reload to update", never on the first install
  // (that would wipe whatever they were typing).
  navigator.serviceWorker.addEventListener("controllerchange", () => {
    if (userAskedReload) location.reload();
  });
}

export async function check(): Promise<UpdateInfo> {
  const p = prefs();
  savePrefs({ last_check_ms: Date.now() });
  if (!isTauri) {
    const reg = await navigator.serviceWorker?.getRegistration();
    await reg?.update().catch(() => {});
    return { available: ui.updateReady, current: __APP_VERSION__, method: "pwa", verification: "verified" };
  }
  return invoke<UpdateInfo>("update_check", { channel: p.channel });
}

export async function install(onProgress?: (pct: number) => void): Promise<void> {
  if (!isTauri) {
    userAskedReload = true;
    if (waiting) waiting.postMessage("skipWaiting");
    else location.reload();
    return;
  }
  const { listen } = await import("@tauri-apps/api/event");
  const off = await listen<number>("update-progress", (e) => onProgress?.(e.payload));
  try {
    await invoke("update_install", { channel: prefs().channel });
  } finally {
    off();
  }
}

/** Desktop: check on launch if the last check was over a day ago (with jitter). */
export async function maybeAutoCheck(): Promise<UpdateInfo | undefined> {
  const p = prefs();
  if (p.interval === "manual") return;
  const period = p.interval === "weekly" ? 7 * 86_400_000 : 86_400_000;
  const jitter = Number(localStorage.getItem("fb.jitter") ?? (() => {
    const j = Math.floor(Math.random() * 2 * 3_600_000);
    localStorage.setItem("fb.jitter", String(j));
    return j;
  })());
  if (Date.now() < p.last_check_ms + period + jitter) return;
  const info = await check().catch(() => undefined);
  if (info?.available && p.mode === "download" && kind !== "web" && info.method === "direct") {
    await invoke("update_download", { channel: p.channel }).catch(() => {});
  }
  return info;
}
