import { describe, expect, it } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import en from "../locales/en.json";

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((f) => (statSync(join(dir, f)).isDirectory() ? files(join(dir, f)) : [join(dir, f)]));
}

describe("i18n", () => {
  it("has an English string for every static key used in the UI", () => {
    const src = files(new URL("..", import.meta.url).pathname).filter((f) => /\.(svelte|ts)$/.test(f) && !f.endsWith(".test.ts"));
    const missing = new Set<string>();
    for (const f of src) {
      for (const m of readFileSync(f, "utf8").matchAll(/\bt\("([a-zA-Z0-9_.]+)"[,)]/g)) {
        if (!m[1].endsWith(".") && !(m[1] in en)) missing.add(m[1]);
      }
    }
    expect([...missing]).toEqual([]);
  });
});
