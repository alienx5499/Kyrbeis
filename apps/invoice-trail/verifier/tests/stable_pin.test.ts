// proves T12.2: the web copy of `stable` must print what the verifier prints.
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { stable as webStable } from "../../web/src/lib/stable.js";
import { stable as verifierStable } from "../src/check.js";

describe("stable_matches_verifier_stable", () => {
  it("prints the same text for any JSON value", () => {
    fc.assert(
      fc.property(fc.jsonValue(), (value) => {
        expect(webStable(value)).toBe(verifierStable(value));
      }),
      { numRuns: 256 },
    );
  });
});
