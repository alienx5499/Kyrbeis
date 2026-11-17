// PIN tests for H3: the size checks, not the root compare, refuse a path of the wrong
// length. Each case builds a proof whose root compare would pass, so only the size check
// can reject it. They hold on current code; the mutation runs in the hardening spec
// (task 5.1) drop one size check each and see one named test fail.
import { describe, expect, it } from "vitest";
import { nodeHash } from "../src/index.js";
import { CON, consistency, INC, inclusion, LEAVES } from "./support/proofs.js";
import { consistencyCase } from "./support/reference.js";

function first<T>(items: readonly T[]): T {
  const item = items[0];
  if (item === undefined) {
    throw new Error("test helper: empty list");
  }
  return item;
}

describe("H3: the proof verifiers refuse a path of the wrong length", () => {
  // proves H3.1, H3.3
  it("inclusion_rejects_short_path_against_inner_node_root", async () => {
    // Leaf 0 of 2, empty path: after the loop s is still 1. The root equals the leaf, so
    // the root compare passes and only the final `s === 0` check refuses it.
    const leaf = first(LEAVES);
    const proof = { leaf_index: 0, tree_size: 2, path: [] };
    await expect(inclusion(leaf, proof, leaf)).resolves.toBe(false);
  });

  // proves H3.2, H3.3
  it("inclusion_rejects_extra_hash_with_recomputed_root", async () => {
    // The valid path of leaf 3 in 7 plus one hash x. The root is recomputed as
    // nodeHash(x, root), which is what the loop produces if step 4a does not stop it.
    const { leaf, proof, root } = INC;
    await expect(inclusion(leaf, proof, root)).resolves.toBe(true);
    const x = new Uint8Array(32).fill(9);
    const longer = { ...proof, path: [...proof.path, x] };
    const forgedRoot = await nodeHash(x, root);
    await expect(inclusion(leaf, longer, forgedRoot)).resolves.toBe(false);
  });

  // proves H3.1, H3.3
  it("consistency_rejects_short_path_against_inner_node_root", async () => {
    // 1 into 3 has a path of two hashes. With only the first, the loop ends with s = 1 and
    // the new root it computes is the root of the first two leaves (an inner node of the
    // 3-tree). Given that root as the new root, only the step-7 `s === 0` check refuses it.
    const { oldRoot, proof } = await consistencyCase(LEAVES, 1, 3);
    expect(proof.path).toHaveLength(2);
    const innerRoot = await nodeHash(oldRoot, first(proof.path));
    const short = { ...proof, path: proof.path.slice(0, 1) };
    await expect(consistency(oldRoot, innerRoot, short)).resolves.toBe(false);
  });

  it("consistency pin fixture: the full proof 1 into 3 is valid", async () => {
    const { oldRoot, newRoot, proof } = await consistencyCase(LEAVES, 1, 3);
    await expect(consistency(oldRoot, newRoot, proof)).resolves.toBe(true);
    await expect(consistency(CON.oldRoot, CON.newRoot, CON.proof)).resolves.toBe(true);
  });
});
