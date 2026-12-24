// The app's layout follows the window, not the device. This is the one place that names the
// breakpoints (mirrored in apps/ios/FluidBudgeting/Sources/Layout.swift), so every screen switches
// at the same sizes. Approved in mockups/adaptive-layout.
//
// The current layout is written to <html> as data attributes, which CSS anywhere can key off:
//   data-layout  phone | medium | wide | verywide | short
//   data-nav     bottom | rail | sidebar
//   data-panes   1 | 2 | 3
//   data-w       compact | medium | expanded | large | xlarge   (width class)
//   data-h       tiny | compact | medium | expanded             (height class)
//   data-kb      present while the on-screen keyboard is up; --kb holds its height
import { flushSync } from "svelte";

/** Sizes in dp (CSS px on web, points on iOS). Width follows Material 3's window size classes. */
export const BREAKPOINTS = {
  width: { compact: 0, medium: 600, expanded: 840, large: 1200, xlarge: 1600 },
  height: { tiny: 0, compact: 360, medium: 480, expanded: 900 },
  /** A narrow, tall window up to this wide is phone-shaped (about 9:16) and gets the phone layout. */
  phoneShape: { maxWidth: 840, maxAspect: 0.6 },
  /** List and detail sit side by side from this width (outside the phone layout). */
  twoPanesFrom: 720,
} as const;

export type WidthClass = keyof typeof BREAKPOINTS.width;
export type HeightClass = keyof typeof BREAKPOINTS.height;
export type LayoutName = "phone" | "medium" | "wide" | "verywide" | "short";
export type Nav = "bottom" | "rail" | "sidebar";
export interface Layout {
  w: WidthClass;
  h: HeightClass;
  layout: LayoutName;
  nav: Nav;
  panes: 1 | 2 | 3;
}

function step<K extends string>(v: number, table: Record<K, number>): K {
  let hit = Object.keys(table)[0] as K;
  for (const [k, min] of Object.entries(table) as [K, number][]) if (v >= min) hit = k;
  return hit;
}

/** Picks the layout for a window of w by h dp. Pure, so it is easy to test. */
export function classify(w: number, h: number): Layout {
  const wc = step(w, BREAKPOINTS.width);
  const hc = step(h, BREAKPOINTS.height);
  const short = h < BREAKPOINTS.height.medium && w > h;
  const phoneShaped = w < BREAKPOINTS.width.medium || (w / h <= BREAKPOINTS.phoneShape.maxAspect && w < BREAKPOINTS.phoneShape.maxWidth);
  let layout: LayoutName;
  if (short) layout = "short";
  else if (phoneShaped) layout = "phone";
  else if (w < BREAKPOINTS.width.expanded) layout = "medium";
  else if (w < BREAKPOINTS.width.xlarge) layout = "wide";
  else layout = "verywide";
  const nav: Nav = layout === "phone" ? "bottom" : layout === "short" || layout === "medium" ? "rail" : "sidebar";
  const panes = layout === "phone" ? 1 : layout === "verywide" ? 3 : w >= BREAKPOINTS.twoPanesFrom ? 2 : 1;
  return { w: wc, h: hc, layout, nav, panes };
}

/** The live layout. Read it in components; it updates as the window changes. */
export const layout = $state<Layout & { kb: number }>({ ...classify(1280, 800), kb: 0 });

const editable = (el: Element | null) =>
  !!el && (el instanceof HTMLTextAreaElement || (el instanceof HTMLInputElement && !/^(checkbox|radio|button|submit|range|color|file)$/.test(el.type)) || (el as HTMLElement).isContentEditable);

/** Starts following the window. Returns a function that stops it. */
export function watchLayout(): () => void {
  const root = document.documentElement;
  // The height without the on-screen keyboard: the keyboard doesn't change the layout, it only
  // takes its height from the bottom, so nothing important ends up behind it.
  let baseH = innerHeight;
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");

  function write(next: Layout, kb: number) {
    Object.assign(layout, next, { kb });
    root.dataset.layout = next.layout;
    root.dataset.nav = next.nav;
    root.dataset.panes = String(next.panes);
    root.dataset.w = next.w;
    root.dataset.h = next.h;
    root.style.setProperty("--kb", kb + "px");
    if (kb) root.dataset.kb = "";
    else delete root.dataset.kb;
  }

  function update() {
    const vv = window.visualViewport;
    const typing = editable(document.activeElement);
    if (!typing) baseH = innerHeight;
    const visible = vv ? vv.height : innerHeight;
    const kb = typing ? Math.max(0, Math.round(baseH - visible)) : 0;
    const next = classify(innerWidth, typing && kb > 120 ? baseH : innerHeight);
    const keyboard = kb > 120 ? kb : 0;
    const big = next.layout !== layout.layout || next.panes !== layout.panes || next.nav !== layout.nav;
    const same = !big && next.w === layout.w && next.h === layout.h && keyboard === layout.kb && root.dataset.layout;
    if (same) return;
    // A gentle cross-fade when the arrangement changes; instant with Reduce motion.
    const doc = document as Document & { startViewTransition?: (cb: () => void) => unknown };
    if (big && root.dataset.layout && doc.startViewTransition && !reduce.matches && !document.hidden) {
      doc.startViewTransition(() => flushSync(() => write(next, keyboard)));
    } else write(next, keyboard);
  }

  let frame = 0;
  const schedule = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(update);
  };
  update();
  addEventListener("resize", schedule);
  window.visualViewport?.addEventListener("resize", schedule);
  document.addEventListener("focusin", schedule);
  document.addEventListener("focusout", schedule);
  return () => {
    removeEventListener("resize", schedule);
    window.visualViewport?.removeEventListener("resize", schedule);
    document.removeEventListener("focusin", schedule);
    document.removeEventListener("focusout", schedule);
  };
}
