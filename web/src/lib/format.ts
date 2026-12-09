import { ui, MASK } from "./state.svelte";

const cache = new Map<string, Intl.NumberFormat>();
function nf(currency: string, compact: boolean, cents: boolean): Intl.NumberFormat {
  const k = `${currency}|${compact}|${cents}`;
  let f = cache.get(k);
  if (!f) {
    f = new Intl.NumberFormat(undefined, {
      style: "currency",
      currency: currency || "USD",
      notation: compact ? "compact" : "standard",
      minimumFractionDigits: cents ? 2 : 0,
      maximumFractionDigits: cents ? 2 : compact ? 1 : 0,
    });
    cache.set(k, f);
  }
  return f;
}

/** Format minor units. Respects "Hide amounts". */
export function money(minor: number, opts: { cents?: boolean; compact?: boolean; sign?: boolean; currency?: string } = {}): string {
  if (ui.hideAmounts) return MASK;
  const v = minor / 100;
  // Compact only pays off from a thousand up; below that show whole units unless cents were asked for.
  const compact = !!opts.compact && Math.abs(v) >= 1000;
  const cents = opts.cents ?? (Math.abs(v) < 1000 && !opts.compact);
  const s = nf(opts.currency ?? ui.currency, compact, cents).format(Math.abs(v));
  if (v < 0) return "−" + s;
  return opts.sign && v > 0 ? "+" + s : s;
}

export function pct(x: number): string {
  return new Intl.NumberFormat(undefined, { style: "percent", maximumFractionDigits: 0 }).format(x);
}

export function day(d: string, style: "short" | "long" = "short"): string {
  const dt = new Date(d + "T12:00:00");
  return dt.toLocaleDateString(undefined, style === "short" ? { month: "short", day: "numeric" } : { year: "numeric", month: "long", day: "numeric" });
}

export function monthName(m: string): string {
  return new Date(m + "-15T12:00:00").toLocaleDateString(undefined, { month: "short" });
}

export function today(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

export function addDays(d: string, n: number): string {
  const dt = new Date(d + "T12:00:00");
  dt.setDate(dt.getDate() + n);
  return `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, "0")}-${String(dt.getDate()).padStart(2, "0")}`;
}

export function ago(ms: number): string {
  const s = Math.round((Date.now() - ms) / 1000);
  const rtf = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });
  if (s < 60) return rtf.format(-s, "second");
  if (s < 3600) return rtf.format(-Math.round(s / 60), "minute");
  if (s < 86400) return rtf.format(-Math.round(s / 3600), "hour");
  return rtf.format(-Math.round(s / 86400), "day");
}
