// proves N10
import { describe, expect, it } from "vitest";
import { layoutCss } from "../src/css/layout.js";
import { styles } from "../src/styles.js";
import { mediaRuleBody, ruleBody } from "./support/css.js";

const PHONE = "(max-width:640px)";

function degrees(body: string): number {
  const m = /rotate\((-?[\d.]+)deg\)/.exec(body);
  if (!m?.[1]) throw new Error(`no rotation in: ${body}`);
  return Math.abs(Number(m[1]));
}

describe("plates_inside_gutter", () => {
  it("phone block caps the Plate rotation below the desktop rotation", () => {
    const phone = mediaRuleBody(styles, PHONE, ".kk-plate");
    expect(degrees(phone)).toBeLessThan(degrees(ruleBody(styles, ".kk-plate")));
  });

  it("phone block insets both tape strips less than the desktop -12px", () => {
    for (const sel of [".kk-plate::before", ".kk-plate::after"]) {
      const body = mediaRuleBody(styles, PHONE, sel);
      const offset = /(?:left|right):\s*(-?[\d.]+)px/.exec(body);
      expect(offset?.[1], sel).toBeDefined();
      expect(Number(offset?.[1]), sel).toBeGreaterThan(-12);
    }
  });

  it("phone block keeps the Plate box inside the gutter", () => {
    const phone = mediaRuleBody(styles, PHONE, ".kk-plate");
    expect(phone).toContain("max-width: calc(100% - 8px)");
  });

  it("the page wrapper clips horizontal overflow", () => {
    expect(ruleBody(layoutCss, ".kk-page")).toContain("overflow-x: clip");
  });
});
