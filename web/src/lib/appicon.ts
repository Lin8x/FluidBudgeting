// The app icon people can choose in Settings > Appearance. The pictures come from design/icons
// (scripts/icons.sh). Each platform switches its own way, and some can only switch part of it:
// `noteKey` is the honest line shown next to the choices.
import { isAndroid, isMac, isTauri, isWindows, kind } from "./platform";

export const APP_ICONS = ["default", "dark", "ocean", "minimal", "mint", "sunset", "grape", "rose"] as const;
export type AppIcon = (typeof APP_ICONS)[number];
const KEY = "fb.appIcon";

export function savedIcon(): AppIcon {
  const v = localStorage.getItem(KEY) as AppIcon | null;
  return v && APP_ICONS.includes(v) ? v : "default";
}

export const noteKey: string = "appIcon.note." + (kind === "android" ? "android" : kind === "web" ? "web" : isMac ? "macos" : isWindows ? "windows" : "linux");

/** Show the icon in the browser tab. */
function setFavicon(v: AppIcon): void {
  const link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
  if (!link) return;
  link.type = v === "default" ? "image/svg+xml" : "image/png";
  link.href = v === "default" ? "./icons/favicon.svg" : `./icons/app/${v}-32.png`;
}

async function apply(v: AppIcon): Promise<void> {
  if (!isTauri) return setFavicon(v);
  const { invoke } = await import("@tauri-apps/api/core");
  await invoke(isAndroid ? "plugin:fbnative|set_app_icon" : "set_app_icon", { name: v });
}

/** Switch, then remember. Throws when the platform refuses, and the old icon stays. */
export async function chooseIcon(v: AppIcon): Promise<void> {
  await apply(v);
  localStorage.setItem(KEY, v);
}

/** On start: browsers and desktop forget the icon when they close. Android keeps it by itself. */
export function restoreIcon(): void {
  const v = savedIcon();
  if (v !== "default" && kind !== "android") apply(v).catch(() => {});
}
