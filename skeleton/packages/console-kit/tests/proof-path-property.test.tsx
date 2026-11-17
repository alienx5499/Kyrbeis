// @vitest-environment jsdom
// Property 1: any single-byte change to a valid proof fails.
import { cleanup, render, waitFor } from "@testing-library/react";
import fc from "fast-check";
import { afterEach, describe, it } from "vitest";
import { ProofPath } from "../src/components/ProofPath.js";
import { flipHexByte } from "./support/flip.js";
import { type InclusionCase, inclusionCase, inclusionProofs } from "./support/vectors.js";

afterEach(cleanup);

type Target = "leaf" | "path" | "root";

function flipped(
  base: InclusionCase,
  target: Target,
  pathIndex: number,
  offset: number,
  mask: number,
): InclusionCase {
  if (target === "leaf") {
    // The revision and the proof both carry the flipped leaf, so only the proof check can catch it.
    const leaf = flipHexByte(base.proof.leaf_hash, offset, mask);
    return {
      ...base,
      revision: { ...base.revision, leaf_hash: leaf },
      proof: { ...base.proof, leaf_hash: leaf },
    };
  }
  if (target === "root") {
    return {
      ...base,
      digest: { ...base.digest, root: flipHexByte(base.digest.root, offset, mask) },
    };
  }
  const path = [...base.proof.path];
  const at = pathIndex % path.length;
  path[at] = flipHexByte(path[at] as string, offset, mask);
  return { ...base, proof: { ...base.proof, path } };
}

describe("ProofPath property", () => {
  it("any_single_byte_change_to_a_valid_proof_fails", async () => {
    // proves C3
    const cases = inclusionProofs.map(inclusionCase);
    const withPath = cases.filter((c) => c.proof.path.length > 0);
    await fc.assert(
      fc.asyncProperty(
        fc.constantFrom<Target>("leaf", "path", "root"),
        fc.nat(),
        fc.nat(),
        fc.nat(),
        fc.integer({ min: 1, max: 255 }),
        async (target, caseIndex, pathIndex, offset, mask) => {
          const pool = target === "path" ? withPath : cases;
          const base = pool[caseIndex % pool.length] as InclusionCase;
          const input = flipped(base, target, pathIndex, offset, mask);
          const { container, unmount } = render(<ProofPath {...input} />);
          try {
            await waitFor(() => {
              const text = container.textContent ?? "";
              if (!/fail|mismatch|does not match/i.test(text))
                throw new Error("no failed state yet");
            });
            if ((container.textContent ?? "").includes("Verified in your browser")) {
              throw new Error("showed Verified in your browser for a changed proof");
            }
          } finally {
            unmount();
          }
        },
      ),
      { numRuns: 256 },
    );
  }, 120_000);
});
