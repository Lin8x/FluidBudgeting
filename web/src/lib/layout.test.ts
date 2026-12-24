import { describe, expect, it } from "vitest";
import { BREAKPOINTS, classify } from "./layout.svelte";

// The shapes from mockups/adaptive-layout, as [width, height, layout, nav, panes].
const SHAPES: [string, number, number, string, string, number][] = [
  ["phone", 390, 844, "phone", "bottom", 1],
  ["desktop window dragged narrow", 420, 900, "phone", "bottom", 1],
  ["phone-shaped wider window", 700, 1240, "phone", "bottom", 1],
  ["phone sideways", 844, 390, "short", "rail", 2],
  ["small phone sideways", 560, 400, "short", "rail", 1],
  ["foldable unfolded", 720, 800, "medium", "rail", 2],
  ["narrow half screen", 640, 900, "medium", "rail", 1],
  ["tablet portrait", 820, 1180, "medium", "rail", 2],
  ["tablet landscape", 1180, 820, "wide", "sidebar", 2],
  ["laptop", 1440, 900, "wide", "sidebar", 2],
  ["short laptop window", 1280, 440, "short", "rail", 2],
  ["split top and bottom", 1440, 340, "short", "rail", 2],
  ["very wide", 1920, 1080, "verywide", "sidebar", 3],
  ["ultrawide", 2560, 1080, "verywide", "sidebar", 3],
];

describe("classify", () => {
  for (const [name, w, h, l, nav, panes] of SHAPES) {
    it(`${name} (${w}×${h}) gets the ${l} layout`, () => {
      expect(classify(w, h)).toMatchObject({ layout: l, nav, panes });
    });
  }
  it("names width and height classes at the shared breakpoints", () => {
    expect(classify(599, 800).w).toBe("compact");
    expect(classify(BREAKPOINTS.width.medium, 800).w).toBe("medium");
    expect(classify(BREAKPOINTS.width.xlarge, 800).w).toBe("xlarge");
    expect(classify(1000, 359).h).toBe("tiny");
    expect(classify(1000, BREAKPOINTS.height.compact).h).toBe("compact");
    expect(classify(1000, BREAKPOINTS.height.expanded).h).toBe("expanded");
  });
  it("never picks the phone layout for a roomy window, whatever the device", () => {
    for (let w = 840; w <= 3840; w += 40) for (let h = 480; h <= 2160; h += 60) expect(classify(w, h).nav).not.toBe("bottom");
  });
  it("always has a layout, even for tiny windows", () => {
    for (let w = 200; w <= 3840; w += 37) for (let h = 200; h <= 2160; h += 41) expect(classify(w, h).layout).toBeTruthy();
  });
});
