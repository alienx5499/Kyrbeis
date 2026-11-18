// proves S10.1
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const components = new URL("../src/components/", import.meta.url);

describe("components_define_no_fetch", () => {
  it("lib/webFetch.ts exists", () => {
    expect(existsSync(new URL("../src/lib/webFetch.ts", import.meta.url))).toBe(true);
  });

  it("no file under components/ calls fetch or defines a fetch adapter", () => {
    const offenders = readdirSync(components)
      .filter((name) => /\.tsx?$/.test(name))
      .filter((name) => {
        const source = readFileSync(new URL(name, components), "utf8");
        return /\bfetch\s*\(|function\s+fetch[A-Z]\w*/.test(source);
      });
    expect(offenders).toEqual([]);
  });
});
