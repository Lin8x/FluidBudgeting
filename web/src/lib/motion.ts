// Motion helpers. Every one of them respects "Reduce motion" (the system setting): numbers
// jump straight to their value and confetti doesn't fall. Timings and curves live in app.css
// as --t-fast, --t-base, --t-slow, --ease-out and --ease-spring; see mockups/onboarding-motion.

export const reduced = (): boolean => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Count a number up from where it was (or zero) to its new value: `use:countUp={{ value, format }}`. */
export function countUp(node: HTMLElement, p: { value: number; format: (v: number) => string; ms?: number }) {
  let from = 0;
  let raf = 0;
  function run(next: typeof p) {
    cancelAnimationFrame(raf);
    const to = next.value;
    if (reduced() || from === to || !Number.isFinite(to)) {
      node.textContent = next.format(to);
      from = to;
      return;
    }
    const start = performance.now();
    const dur = next.ms ?? 800;
    const a = from;
    const step = (now: number) => {
      const k = Math.min(1, (now - start) / dur);
      const e = 1 - (1 - k) ** 3;
      node.textContent = next.format(Math.round(a + (to - a) * e));
      if (k < 1) raf = requestAnimationFrame(step);
    };
    from = to;
    raf = requestAnimationFrame(step);
  }
  run(p);
  return { update: run, destroy: () => cancelAnimationFrame(raf) };
}

/** A short burst of confetti from a point on screen (viewport pixels). */
export function confetti(x: number, y: number, pieces = 34): void {
  if (reduced() || typeof document === "undefined") return;
  const cols = ["var(--series-1)", "var(--series-2)", "var(--series-3)", "var(--good)", "var(--accent)", "#f5c542"];
  for (let i = 0; i < pieces; i++) {
    const c = document.createElement("i");
    c.className = "confetti";
    c.setAttribute("aria-hidden", "true");
    c.style.left = x + "px";
    c.style.top = y + "px";
    c.style.background = cols[i % cols.length];
    document.body.append(c);
    const a = Math.random() * Math.PI * 2;
    const d = 80 + Math.random() * 130;
    const dx = Math.cos(a) * d;
    const dy = Math.sin(a) * d * 0.7 - 60;
    const anim = c.animate(
      [
        { transform: "translate(0,0) rotate(0)", opacity: 1 },
        { transform: `translate(${dx}px,${dy}px) rotate(${Math.random() * 360}deg)`, opacity: 1, offset: 0.55 },
        { transform: `translate(${dx * 1.15}px,${dy + 150}px) rotate(${Math.random() * 720}deg)`, opacity: 0 },
      ],
      { duration: 1200 + Math.random() * 500, easing: "cubic-bezier(.2,.7,.4,1)" },
    );
    anim.onfinish = () => c.remove();
  }
}

/** Confetti from the middle of an element. */
export function confettiAt(el: Element | null | undefined): void {
  if (!el) return;
  const r = el.getBoundingClientRect();
  confetti(r.left + r.width / 2, r.top + r.height / 2);
}

/** Has a goal just crossed 50%, 75% or 100% since we last saw it? Remembers per goal on this device. */
export function milestone(id: string, progress: number): number | null {
  const key = "fb.goalSeen." + id;
  let seen = NaN;
  try {
    seen = parseFloat(localStorage.getItem(key) ?? "");
    localStorage.setItem(key, String(progress));
  } catch {
    return null;
  }
  if (!Number.isFinite(seen)) return null; // first time we see it: no celebration
  return [100, 75, 50].find((m) => seen < m && progress >= m) ?? null;
}
