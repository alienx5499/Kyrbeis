// proves H15.10
import { describe, expect, it } from "vitest";
import { styles } from "../src/styles.js";
import { ruleBody } from "./support/css.js";

const css = [
  ".a{color:red;margin:0}",
  ".b{color:blue;padding:4px}",
  "@media (min-width:900px){.a{color:green}}",
  ".aa{color:pink}",
].join("\n");

describe("ruleBody reads only the named rule (H15.10)", () => {
  it("returns the body of the exact selector, outside any @media block", () => {
    expect(ruleBody(css, ".a")).toBe("color:red;margin:0");
    expect(ruleBody(css, ".b")).toBe("color:blue;padding:4px");
  });

  it("does not match a longer selector that starts the same way", () => {
    expect(ruleBody(css, ".aa")).toBe("color:pink");
    expect(() => ruleBody(css, ".a b")).toThrow(/no rule for \.a b/);
  });

  it("mutating a value outside the rule does not change the result", () => {
    const before = ruleBody(css, ".a");
    const outside = css
      .replace("color:blue;padding:4px", "color:red;padding:9px")
      .replace("color:green", "color:red")
      .replace("color:pink", "margin:0;color:red");
    expect(outside).not.toBe(css);
    expect(ruleBody(outside, ".a")).toBe(before);
  });

  it("does not see a value that exists only in another rule", () => {
    expect(ruleBody(css, ".a")).not.toContain("blue");
    expect(ruleBody(css, ".a")).not.toContain("green");
  });

  it("on the real stylesheet, a rule added elsewhere leaves another rule's body alone", () => {
    const before = ruleBody(styles, ".kk-seal-circle");
    const mutated = `.kk-other{background:var(--color-red)}\n${styles}\n.kk-tail{border:1px solid red}`;
    expect(ruleBody(mutated, ".kk-seal-circle")).toBe(before);
  });
});
