// Minimal i18n: message catalogs per locale with {placeholders}, plus Intl formatting.
// Only English ships today; add a file in ../locales and list it here to translate.
import en from "../locales/en.json";

type Catalog = Record<string, string>;
const catalogs: Record<string, Catalog> = { en };
export const locales = Object.keys(catalogs);

let current: Catalog = en;
export let locale = "en";

export function setLocale(l: string): void {
  const base = l.split("-")[0];
  locale = catalogs[l] ? l : catalogs[base] ? base : "en";
  current = catalogs[locale];
  document.documentElement.lang = locale;
}
setLocale(typeof navigator !== "undefined" ? navigator.language : "en");

export function t(key: string, vars: Record<string, string | number> = {}): string {
  // Plurals: "key.one" is used when n is 1 (enough for English; extend per locale with Intl.PluralRules).
  const k = vars.n !== undefined && new Intl.PluralRules(locale).select(Number(vars.n)) === "one" && (current[key + ".one"] ?? (en as Catalog)[key + ".one"]) ? key + ".one" : key;
  const s = current[k] ?? (en as Catalog)[k] ?? key;
  return s.replace(/\{(\w+)\}/g, (_, k) => String(vars[k] ?? ""));
}
