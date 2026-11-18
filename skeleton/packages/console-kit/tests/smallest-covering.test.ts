// proves S10.3
import { describe, expect, it } from "vitest";
import type { DigestJson } from "../src/api-types.js";
import * as kit from "../src/index.js";
import { smallestCovering } from "../src/lib/digestPick.js";

const dg = (id: string, tip_seq: number): DigestJson => ({
  id,
  tip_seq,
  tree_size: tip_seq + 1,
  root: "00".repeat(32),
  issued_at: "2026-01-01T00:00:00Z",
});

describe("smallest_covering_table", () => {
  const cases: [string, DigestJson[], number, string | undefined][] = [
    ["empty list", [], 0, undefined],
    ["none covers", [dg("a", 1), dg("b", 2)], 5, undefined],
    ["exact tip equals seq", [dg("a", 5)], 5, "a"],
    ["smallest tip_seq >= seq", [dg("big", 9), dg("mid", 4), dg("small", 2)], 3, "mid"],
    ["skips digests below seq", [dg("low", 1), dg("hit", 7)], 4, "hit"],
    ["tie keeps the first listed", [dg("first", 6), dg("second", 6)], 5, "first"],
  ];
  for (const [name, digests, seq, want] of cases) {
    it(name, () => {
      expect(smallestCovering(digests, seq)?.id).toBe(want);
    });
  }

  it("returns undefined, not null, when none covers", () => {
    expect(smallestCovering([dg("a", 1)], 9)).toBeUndefined();
  });

  it("is exported from the Kit index", () => {
    expect(kit.smallestCovering).toBe(smallestCovering);
  });
});
