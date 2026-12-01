// Form errors in plain words, under the field. Some webviews (WebKitGTK on Linux) show the
// browser's validation bubble with no text at all, so the app shows its own message instead.
import { t } from "./i18n";

function message(el: HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement): string {
  const v = el.validity;
  const input = el as HTMLInputElement;
  if (v.valueMissing) return el.tagName === "SELECT" ? t("valid.choose") : t("valid.required");
  if (v.badInput) return t("valid.number");
  if (v.rangeUnderflow) return t("valid.min", { n: input.min });
  if (v.rangeOverflow) return t("valid.max", { n: input.max });
  if (v.stepMismatch) return input.step === "1" || !input.step ? t("valid.whole") : t("valid.step", { n: input.step });
  if (v.typeMismatch) return input.type === "url" ? t("valid.url") : input.type === "email" ? t("valid.email") : t("valid.format");
  if (v.tooShort) return t("valid.tooShort", { n: input.minLength });
  if (v.patternMismatch) return input.title || t("valid.format");
  return el.validationMessage || t("valid.format");
}

function slot(el: Element): HTMLElement {
  const host = el.closest("label.field") ?? el.parentElement!;
  let s = host.querySelector<HTMLElement>(":scope > .field-error");
  if (!s) {
    s = document.createElement("span");
    s.className = "field-error";
    s.setAttribute("role", "alert");
    host.appendChild(s);
  }
  return s;
}

export function installValidation(): void {
  let first = true;
  document.addEventListener(
    "invalid",
    (e) => {
      const el = e.target as HTMLInputElement;
      e.preventDefault();
      el.setAttribute("aria-invalid", "true");
      slot(el).textContent = message(el);
      if (first) {
        el.focus();
        first = false;
        queueMicrotask(() => (first = true));
      }
    },
    true,
  );
  const clear = (e: Event) => {
    const el = e.target as HTMLInputElement;
    if (el.getAttribute?.("aria-invalid") !== "true") return;
    if (el.validity && !el.validity.valid) { slot(el).textContent = message(el); return; }
    el.removeAttribute("aria-invalid");
    (el.closest("label.field") ?? el.parentElement)?.querySelector(":scope > .field-error")?.remove();
  };
  document.addEventListener("input", clear, true);
  document.addEventListener("change", clear, true);
}
