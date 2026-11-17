// @vitest-environment jsdom
// The proof and the anchor must belong to the revision and digest on screen, not just be valid in themselves.
import { canonicalPreimage, leafHash, toHex } from "@kyrbeis/hash";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { AnchorJson } from "../src/api-types.js";
import { AnchorBadge, anchorView } from "../src/components/AnchorBadge.js";
import { ProofPath } from "../src/components/ProofPath.js";

afterEach(cleanup);

const canonical = {
  v: 1,
  ledger: "demo",
  seq: 0,
  block_height: 0,
  table: "invoices",
  document_id: "0192000a-0000-7000-8000-00000000000a",
  version: 0,
  op: "put" as const,
  meta: { actor: "clerk-1", reason: null, at: "2026-11-01T00:00:00Z" },
  data: { amount: 100 },
};

async function oneLeafCase() {
  const leaf = toHex(await leafHash(canonicalPreimage(canonical)));
  return {
    revision: { seq: 0, leaf_hash: leaf, canonical },
    proof: { leaf_index: 0, tree_size: 1, leaf_hash: leaf, path: [] },
    digest: { root: leaf, tree_size: 1 },
  };
}

describe("ProofPath binds the proof to the revision", () => {
  it("verifies when the revision content hashes to the proved leaf", async () => {
    const c = await oneLeafCase();
    render(<ProofPath revision={c.revision} proof={c.proof} digest={c.digest} />);
    expect((await screen.findAllByText("Verified in your browser")).length).toBeGreaterThan(0);
  });

  it("fails on the leaf when the shown content was changed", async () => {
    const c = await oneLeafCase();
    const tampered = { ...c.revision, canonical: { ...canonical, data: { amount: 999 } } };
    render(<ProofPath revision={tampered} proof={c.proof} digest={c.digest} />);
    expect((await screen.findAllByText(/leaf/i)).length).toBeGreaterThan(0);
    expect(screen.queryByText("Verified in your browser")).toBeNull();
  });

  it("fails on the leaf when the content is not JSON", async () => {
    const c = await oneLeafCase();
    render(
      <ProofPath revision={{ ...c.revision, canonical: null }} proof={c.proof} digest={c.digest} />,
    );
    expect((await screen.findAllByText(/leaf/i)).length).toBeGreaterThan(0);
    expect(screen.queryByText("Verified in your browser")).toBeNull();
  });

  it("fails on the leaf when the proof is for another position", async () => {
    const c = await oneLeafCase();
    render(<ProofPath revision={{ ...c.revision, seq: 5 }} proof={c.proof} digest={c.digest} />);
    expect((await screen.findAllByText(/leaf/i)).length).toBeGreaterThan(0);
    expect(screen.queryByText("Verified in your browser")).toBeNull();
  });
});

const HASH = "00000000000000000001a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7";
const ROOT = "ab".repeat(32);
const confirmed = {
  digest_id: "d1",
  ledger: "demo",
  root: ROOT,
  version: 1,
  state: "confirmed",
  bitcoin_height: 850123,
  bitcoin_block_hash: HASH,
} as unknown as AnchorJson;

describe("AnchorBadge binds the anchor to the digest", () => {
  it("confirms only when digest id and root match", () => {
    expect(anchorView(confirmed, { id: "d1", root: ROOT.toUpperCase() }).text).toContain(
      "Confirmed at block 850123",
    );
  });

  it("does not confirm an anchor for another digest", () => {
    expect(anchorView(confirmed, { id: "d2", root: ROOT }).text).not.toContain("Confirmed");
    expect(anchorView(confirmed, { id: "d1", root: "cd".repeat(32) }).text).not.toContain(
      "Confirmed",
    );
    render(<AnchorBadge anchor={confirmed} expected={{ id: "d2", root: ROOT }} />);
    expect(screen.queryByText(/Confirmed/)).toBeNull();
  });
});
