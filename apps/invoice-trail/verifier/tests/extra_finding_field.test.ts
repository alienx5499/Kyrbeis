// proves T14.4 (the offline verifier ignores an unknown extra field on a finding)
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { verifyBundle } from "../src/check.js";

const sampleText = readFileSync(
  join(import.meta.dirname, "..", "fixtures", "bundle.sample.json"),
  "utf8",
);

describe("extra_finding_field_accepted (offline verifier)", () => {
  it("verifies a bundle that carries a finding with an unknown extra field", async () => {
    const bundle = JSON.parse(sampleText) as Record<string, unknown>;
    bundle.findings = [
      { kind: "revision_altered", seq: 2, expected_position: 2, unknown_extra: "x" },
    ];
    const r = await verifyBundle(bundle);
    expect(r.bundleErrors).toEqual([]);
    expect(r.ok).toBe(true);
  });
});
