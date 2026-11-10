// @vitest-environment jsdom
// proves C3 (examples; the property over all byte flips is proof-path-property)
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ProofPath } from "../src/components/ProofPath.js";
import { flipHexByte } from "./support/flip.js";
import { type InclusionCase, inclusionCase, inclusionProofs } from "./support/vectors.js";

afterEach(cleanup);

const VERIFIED = "Verified in your browser";

function view(c: InclusionCase) {
  return render(<ProofPath revision={c.revision} proof={c.proof} digest={c.digest} />);
}

function region(container: HTMLElement): string {
  return container.querySelector("[aria-live]")?.textContent ?? "";
}

async function expectFailed(container: HTMLElement, part: RegExp) {
  await waitFor(() => expect(region(container)).toMatch(part));
  expect(document.body.textContent).not.toContain(VERIFIED);
}

const withPath = inclusionProofs.find((v) => v.path.length > 0);
if (withPath === undefined) throw new Error("no vector with a non-empty path");
const base = (): InclusionCase => inclusionCase(withPath);

describe("ProofPath verified (C3.1, C3.2, C13.1)", () => {
  it("has vectors to run over", () => {
    expect(inclusionProofs.length).toBeGreaterThan(0);
  });

  for (const [i, v] of inclusionProofs.entries()) {
    it(`proof_path_shows_verified_for_valid_proof #${i} (index ${v.leaf_index}, size ${v.tree_size})`, async () => {
      const { container } = view(inclusionCase(v));
      await waitFor(() => expect(region(container)).toContain(VERIFIED));
    });
  }

  it("lists the leaf, every path node and the root in hex (C3.6)", async () => {
    const c = base();
    const { container } = view(c);
    await waitFor(() => expect(region(container)).toContain(VERIFIED));
    const hexes = Array.from(container.querySelectorAll("code.hex")).map((e) => e.textContent);
    for (const h of [c.proof.leaf_hash, ...c.proof.path, c.digest.root]) {
      expect(hexes).toContain(h);
    }
  });

  it("ignores a server valid flag (C3.6)", async () => {
    const c = base();
    const proof = { ...c.proof, valid: false } as typeof c.proof;
    const { container } = render(
      <ProofPath revision={c.revision} proof={proof} digest={c.digest} />,
    );
    await waitFor(() => expect(region(container)).toContain(VERIFIED));
  });

  it("does not trust a server valid flag of true on a bad proof (C3.6)", async () => {
    const c = base();
    const root = flipHexByte(c.digest.root, 0, 1);
    const proof = { ...c.proof, valid: true } as typeof c.proof;
    const { container } = render(
      <ProofPath revision={c.revision} proof={proof} digest={{ ...c.digest, root }} />,
    );
    await expectFailed(container, /root/i);
  });
});

describe("ProofPath failed (C3.3, C3.4, C3.5, C13.2)", () => {
  it("proof_path_shows_failed_for_flipped_byte: root", async () => {
    const c = base();
    const { container } = view({
      ...c,
      digest: { ...c.digest, root: flipHexByte(c.digest.root, 3, 0x10) },
    });
    await expectFailed(container, /root/i);
  });

  it("proof_path_shows_failed_for_flipped_byte: path node", async () => {
    const c = base();
    const path = [...c.proof.path];
    path[0] = flipHexByte(path[0] as string, 5, 0x01);
    const { container } = view({ ...c, proof: { ...c.proof, path } });
    await expectFailed(container, /leaf|path node|root/i);
  });

  it("proof_path_shows_failed_for_flipped_byte: leaf (both copies agree)", async () => {
    const c = base();
    const leaf = flipHexByte(c.proof.leaf_hash, 0, 0xff);
    const { container } = view({
      ...c,
      revision: { ...c.revision, leaf_hash: leaf },
      proof: { ...c.proof, leaf_hash: leaf },
    });
    await expectFailed(container, /leaf|root/i);
  });

  it("names the leaf when the revision leaf hash differs from the proof leaf_hash (C3.4)", async () => {
    const c = base();
    const { container } = view({
      ...c,
      revision: { ...c.revision, leaf_hash: flipHexByte(c.revision.leaf_hash, 1, 0x02) },
    });
    await expectFailed(container, /leaf/i);
  });

  it("compares leaf hashes case-insensitively (C3.4)", async () => {
    const c = base();
    const { container } = view({
      ...c,
      revision: { ...c.revision, leaf_hash: c.revision.leaf_hash.toUpperCase() },
    });
    await waitFor(() => expect(region(container)).toContain(VERIFIED));
  });

  it("names the leaf for a non-hex leaf hash (C3.5)", async () => {
    const c = base();
    const bad = "zz".repeat(32);
    const { container } = view({
      ...c,
      revision: { ...c.revision, leaf_hash: bad },
      proof: { ...c.proof, leaf_hash: bad },
    });
    await expectFailed(container, /leaf/i);
  });

  it("names a path node for a short path node (C3.5)", async () => {
    const c = base();
    const path = [...c.proof.path];
    path[0] = (path[0] as string).slice(2);
    const { container } = view({ ...c, proof: { ...c.proof, path } });
    await expectFailed(container, /path node/i);
  });

  it("names a path node for a non-hex path node (C3.5)", async () => {
    const c = base();
    const path = [...c.proof.path];
    path[path.length - 1] = "g".repeat(64);
    const { container } = view({ ...c, proof: { ...c.proof, path } });
    await expectFailed(container, /path node/i);
  });

  it("names the root for an odd-length root (C3.5)", async () => {
    const c = base();
    const { container } = view({
      ...c,
      digest: { ...c.digest, root: c.digest.root.slice(1) },
    });
    await expectFailed(container, /root/i);
  });

  it("names the root for a non-hex root (C3.5)", async () => {
    const c = base();
    const { container } = view({ ...c, digest: { ...c.digest, root: "xyz".repeat(21) + "x" } });
    await expectFailed(container, /root/i);
  });

  it("fails and names the root when proof and digest tree_size differ (C3.2)", async () => {
    const c = base();
    const { container } = view({
      ...c,
      digest: { ...c.digest, tree_size: c.digest.tree_size + 1 },
    });
    await expectFailed(container, /root/i);
  });
});

describe("ProofPath announces the result (C8.3)", () => {
  it("puts the verified result in an aria-live region", async () => {
    const { container } = view(base());
    await waitFor(() => expect(region(container)).toContain(VERIFIED));
    expect(container.querySelector("[aria-live]")).not.toBeNull();
  });

  it("puts the failed result in the same kind of region", async () => {
    const c = base();
    const { container } = view({
      ...c,
      digest: { ...c.digest, root: flipHexByte(c.digest.root, 0, 1) },
    });
    await expectFailed(container, /root/i);
    expect(screen.queryByText(VERIFIED)).toBeNull();
  });
});
