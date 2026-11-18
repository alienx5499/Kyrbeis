// revision_check_shared: the one revision-proof check, over the shared table and a property.
// proves T9.1, T9.4
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { verifyRevision } from "../src/index.js";
import { flipHex, MAX_LEAVES, makeCase, ROWS } from "./support/revision-table.js";

describe("revision_check_shared (hash package)", () => {
  it.each(ROWS)("$name", async ({ value, expected }) => {
    expect(await verifyRevision(value.revision, value.inclusion, value.digest)).toBe(expected);
  });
});

const mixCase = (hex: string, mask: boolean[]): string =>
  [...hex].map((ch, i) => (mask[i % mask.length] ? ch.toUpperCase() : ch)).join("");

describe("revision_check_shared property", () => {
  // proves T9.4: any letter case of any hash gives the same answer; a leaf index at or
  // beyond the tree size always fails on the leaf.
  it("letter case never changes the answer", async () => {
    await fc.assert(
      fc.asyncProperty(
        fc.integer({ min: 0, max: 40 }),
        fc.integer({ min: 0, max: 45 }),
        fc.array(fc.boolean(), { minLength: 1, maxLength: 64 }),
        async (size, seq, mask) => {
          const c = await makeCase(size, seq);
          const lower = await verifyRevision(c.revision, c.inclusion, c.digest);
          c.revision.leaf_hash = mixCase(c.revision.leaf_hash, mask);
          c.inclusion.leaf_hash = mixCase(c.inclusion.leaf_hash, mask);
          c.inclusion.path = c.inclusion.path.map((h) => mixCase(h, mask));
          c.digest.root = mixCase(c.digest.root, mask);
          const mixed = await verifyRevision(c.revision, c.inclusion, c.digest);
          expect(mixed).toBe(lower);
          expect(lower).toBe(seq < size ? null : "leaf");
        },
      ),
      { numRuns: 256 },
    );
  });

  it("any flipped hash fails", async () => {
    await fc.assert(
      fc.asyncProperty(
        fc.integer({ min: 1, max: MAX_LEAVES }),
        fc.nat(MAX_LEAVES),
        fc.nat(8),
        async (size, pick, which) => {
          const c = await makeCase(size, pick % size);
          const n = c.inclusion.path.length;
          const slot = which % (n + 1);
          if (slot === n) c.digest.root = flipHex(c.digest.root);
          else c.inclusion.path[slot] = flipHex(c.inclusion.path[slot] as string);
          expect(await verifyRevision(c.revision, c.inclusion, c.digest)).not.toBeNull();
        },
      ),
      { numRuns: 256 },
    );
  });
});
