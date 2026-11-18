import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { smallestCovering } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { assembleBundle, type BundleInput, bundleText } from "../src/lib/bundle.js";

const DIR = fileURLToPath(new URL("../../verifier/fixtures/", import.meta.url));

describe("one proof-bundle contract", () => {
  // proves S8.1, S8.2
  it("rust_and_web_bundles_identical", () => {
    const input = JSON.parse(readFileSync(`${DIR}bundle_history.json`, "utf8")) as BundleInput;
    const golden = readFileSync(`${DIR}bundle_golden.json`, "utf8");
    const digest =
      smallestCovering(
        [input.digest as never],
        (input.history[input.history.length - 1] as { seq: number }).seq,
      ) ?? null;
    const bundle = assembleBundle({ ...input, digest });
    const mine = bundleText(bundle);
    expect(JSON.parse(mine)).toEqual(JSON.parse(golden));
    expect(mine).toBe(golden);
  });
});
