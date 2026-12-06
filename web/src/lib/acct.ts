// Account types: the list comes from the core (`account_types`), labels from en.json.
import { call } from "./core";
import { t } from "./i18n";

export interface AcctType { id: string; label: string; section: string; kind: string; group: string; tax: string; access: string; limit: string }
export interface Catalog { sections: string[]; types: AcctType[]; purposes: string[]; limits: Record<string, any>[] }

/** Base yearly limit in dollars for a family (work, ira, simple, hsa) and year; newest known year after that. */
export function baseLimit(c: Catalog, family: string, year: number): number {
  const y = [...c.limits].reverse().find((l) => l.year <= year) ?? c.limits[0];
  return family === "hsa" ? y.hsa_self : (y[family] ?? 0);
}

let cached: Promise<Catalog> | null = null;
export function catalog(): Promise<Catalog> {
  return (cached ??= call<Catalog>("account_types"));
}

export const CASH = ["checking", "savings", "hysa", "money_market", "cd", "cash"];
export const typeLabel = (id: string) => (id ? t("atype." + id) : t("at.needs"));

/** Colours per split, shared by the bars and legends. */
export const LENS_KEYS: Record<string, string[]> = {
  type: ["cash", "investments", "retirement", "property"],
  tax: ["cash", "taxable", "pre_tax", "tax_free", "property"],
  access: ["now", "days", "retirement", "hard"],
};
const GROUP_COLOR: Record<string, string> = { cash: "var(--series-1)", investments: "var(--series-3)", retirement: "var(--series-ret)", property: "var(--series-2)", debt: "var(--bad)" };
const TAX_COLOR: Record<string, string> = { cash: "var(--series-cash)", taxable: "var(--series-1)", pre_tax: "var(--warn)", tax_free: "var(--good)", property: "var(--series-2)" };
const ACCESS_COLOR: Record<string, string> = { now: "var(--series-1)", days: "var(--series-3)", retirement: "var(--series-ret)", hard: "var(--series-2)" };
export function lensColor(lens: string, key: string): string {
  return (lens === "tax" ? TAX_COLOR : lens === "access" ? ACCESS_COLOR : GROUP_COLOR)[key] ?? "var(--text-3)";
}
export function lensName(lens: string, key: string): string {
  return t((lens === "tax" ? "ntax." : lens === "access" ? "nacc." : "nwg.") + key);
}
export const groupColor = (g: string) => GROUP_COLOR[g] ?? "var(--text-3)";
