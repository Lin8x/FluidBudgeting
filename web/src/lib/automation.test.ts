import { beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  Object.assign(globalThis, { localStorage: { getItem: () => null, setItem() {}, removeItem() {} }, document: { documentElement: {} } });
  return { http: vi.fn(), call: vi.fn(), settings: {} as Record<string, any>, ui: { locked: false, settings: {} as Record<string, any>, online: true } };
});
vi.mock("./platform", () => ({ http: h.http, notify: vi.fn() }));
vi.mock("./core", () => ({ call: h.call, onWrite: vi.fn() }));
vi.mock("./state.svelte", () => ({ ui: h.ui, toast: vi.fn(), refresh: vi.fn() }));
vi.mock("./backup", () => ({ runDue: vi.fn(async () => {}) }));

import { connectSimplefin, due, errText, runAuto } from "./automation";

const HOUR = 3_600_000;

describe("automatic sync", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    Object.defineProperty(navigator, "onLine", { value: true, configurable: true });
    h.settings = { simplefin_connected: true, auto_prices: false, budget_alerts: false };
    h.call.mockImplementation(async (cmd: string, a: any) => {
      if (cmd === "settings") return { ...h.settings };
      if (cmd === "set_setting") h.settings[a.key] = a.value;
      if (cmd === "simplefin_request") return { url: "https://bank.example", auth: "x" };
      if (cmd === "simplefin_apply") return { errors: ["Reconnect Ally"] };
      return {};
    });
  });

  it("waits an hour after a failed try", () => {
    const now = 100 * HOUR;
    expect(due(now, 0, 0, 4 * HOUR)).toBe(true);
    expect(due(now, 0, now - HOUR / 2, 4 * HOUR)).toBe(false);
    expect(due(now, now - 3 * HOUR, 0, 4 * HOUR)).toBe(false);
  });

  it("keeps a native failure's text, remembers it and doesn't retry right away", async () => {
    h.http.mockRejectedValue("error sending request");
    expect(await runAuto()).toEqual(["error sending request"]);
    expect(h.settings.bank_errors).toEqual(["error sending request"]);
    expect(await runAuto()).toEqual([]);
    expect(h.http).toHaveBeenCalledTimes(1);
    await runAuto(true);
    expect(h.http).toHaveBeenCalledTimes(2);
  });

  it("passes on what the bank needs fixed", async () => {
    h.http.mockResolvedValue({ status: 200, body: "{}" });
    expect(await runAuto()).toEqual(["Reconnect Ally"]);
    expect(h.settings.bank_synced_at).toBeGreaterThan(0);
  });

  it("brings accounts in right after connecting", async () => {
    h.settings = {};
    h.ui.settings = {};
    h.http.mockResolvedValue({ status: 200, body: "https://u:p@bank.example" });
    await connectSimplefin("token");
    expect(h.call).toHaveBeenCalledWith("simplefin_apply", expect.anything());
  });

  it("reads strings and errors", () => {
    expect(errText("a")).toBe("a");
    expect(errText(new Error("b"))).toBe("b");
  });
});
