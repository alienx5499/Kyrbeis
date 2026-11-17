// Fixtures for the JournalExplorer tests: real proofs, digests and the fake API routes.
import type { AnchorJson, DigestJson, RevisionJson } from "../../src/api-types.js";
import type { FakeRoutes } from "./fakeFetch.js";
import { preimage, realCase } from "./realTree.js";
import { inclusionProofs } from "./vectors.js";

export const BASE = "http://api.test";
export const LEDGER = "demo";
export const HASH = "00000000000000000001a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7";

// Vector: leaf 3 of a 7-leaf tree. Its digest (tree_size 7) is the one the proof verifies against.
export const vector = inclusionProofs.find((v) => v.leaf_index === 3 && v.tree_size === 7);
if (vector === undefined) throw new Error("vector 3/7 missing");
export const good = await realCase(3, 7); // real preimages, so content binds to the proved leaf
export const SEQ = good.revision.seq;

export const digestOld: DigestJson = {
  id: "digest-4",
  tip_seq: 3,
  tree_size: 4,
  root: "11".repeat(32),
  issued_at: "2025-03-01T00:00:00Z",
};
export const digestGood: DigestJson = {
  id: good.digest.id,
  tip_seq: good.digest.tip_seq,
  tree_size: good.digest.tree_size,
  root: good.digest.root,
  issued_at: "2025-03-02T00:00:00Z",
};
// Newest overall, but its tree_size (3) does not exceed seq 3, so it cannot cover the revision.
export const digestTooSmall: DigestJson = {
  id: "digest-3",
  tip_seq: 2,
  tree_size: 3,
  root: "22".repeat(32),
  issued_at: "2025-03-03T00:00:00Z",
};

export function rev(
  version: number,
  seq: number,
  leaf_hash: string,
  superseded: boolean,
): RevisionJson {
  return {
    seq,
    table: "invoices",
    document_id: "doc-1",
    version,
    deleted: false,
    superseded,
    leaf_hash,
    canonical: preimage(seq, version) as unknown as RevisionJson["canonical"],
  };
}
export const revisions = [
  rev(1, SEQ, good.revision.leaf_hash, true),
  rev(2, 5, await good.leafOf(5, 2), false),
];

export const confirmed: AnchorJson = {
  digest_id: digestGood.id,
  ledger: LEDGER,
  root: digestGood.root,
  version: 1,
  attempts: 1,
  requested_at: 1_700_000_000,
  submitted_at: 1_700_000_100,
  state: "confirmed",
  bitcoin_height: 850_123,
  bitcoin_block_hash: HASH,
  proof_hex: "00",
};

export const L = `${BASE}/ledgers/${LEDGER}`;
export const URL_DIGESTS = `${L}/digests`;
export const URL_HISTORY = `${L}/documents/invoices/doc-1/history`;
export const URL_INCLUSION = `${L}/proofs/inclusion?seq=${SEQ}&digest=${digestGood.id}`;
export const URL_ANCHOR = `${L}/anchors/${digestGood.id}`;
export const URL_VERIFY = `${L}/verify`;

export function routes(over: FakeRoutes = {}): FakeRoutes {
  return {
    [URL_DIGESTS]: { body: [digestOld, digestGood, digestTooSmall] },
    [URL_HISTORY]: { body: revisions },
    [URL_INCLUSION]: { body: good.proof },
    [URL_ANCHOR]: { body: confirmed },
    [URL_VERIFY]: {
      body: { findings: [], incomplete: [], truncated: false, clean: true, complete: true },
    },
    ...over,
  };
}
