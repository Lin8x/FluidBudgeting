// Color that deepens with the size of a change: a small move is a hint of green or red,
// a big one is fully saturated. `scale` is the size (same units as `value`) that reads as "big".

function strength(value: number, scale: number): number {
  if (!value || !scale) return 0;
  return Math.min(1, Math.abs(value) / scale);
}

/** Text color for a change. `goodWhenUp` false for spending and prices. */
export function toneColor(value: number, scale: number, goodWhenUp = true): string {
  const s = strength(value, scale);
  if (!s) return "var(--text-2)";
  const good = value > 0 === goodWhenUp;
  return `color-mix(in srgb, var(${good ? "--good" : "--bad"}) ${Math.round(45 + 55 * s)}%, var(--text-2))`;
}

/** Background tint for a table cell. */
export function heat(value: number, scale: number, goodWhenUp = true): string {
  const s = strength(value, scale);
  if (!s) return "transparent";
  const good = value > 0 === goodWhenUp;
  return `color-mix(in srgb, var(${good ? "--good" : "--bad"}) ${Math.round(6 + 30 * s)}%, transparent)`;
}

/** Bolder type for bigger moves. */
export function toneWeight(value: number, scale: number): number {
  return strength(value, scale) > 0.6 ? 700 : 600;
}
