// The one table of revision-proof cases (trust-fixes T9, `revision_check_shared`).
// The hash test, the console-kit ProofPath test and the offline verifier test all run
// every row, so the three cannot disagree. Leaves hold real canonical preimages and the
// paths come from the independent reference prover; nothing here uses the code under test.

import type { PreimageInput } from "../../src/index.js";
import { canonicalPreimage, leafHash, toHex } from "../../src/index.js";
import { inclusionPath, mth } from "./reference.js";

/** Which part of a revision proof failed; null means the revision is proven. */
export type ExpectedPart = "leaf" | "path" | "root" | null;

export interface RevisionCase {
  revision: { canonical: PreimageInput; leaf_hash: string; seq: number };
  inclusion: { leaf_index: number; tree_size: number; leaf_hash: string; path: string[] };
  digest: { root: string; tree_size: number; tip_seq: number };
}

export interface Row {
  name: string;
  expected: ExpectedPart;
  value: RevisionCase;
}

export const MAX_LEAVES = 48;

export function preimageAt(seq: number): PreimageInput {
  return {
    v: 1,
    ledger: "demo",
    seq,
    block_height: seq,
    table: "invoices",
    document_id: "01920000-0000-7000-8000-000000000001",
    version: seq,
    op: "put",
    meta: { actor: "clerk-1", reason: null, at: "2026-11-01T00:00:00Z" },
    data: { n: seq },
  } as PreimageInput;
}

const PREIMAGES = Array.from({ length: MAX_LEAVES }, (_, i) => preimageAt(i));
const LEAVES = await Promise.all(PREIMAGES.map((p) => leafHash(canonicalPreimage(p))));

/**
 * A proof for revision `seq` against a digest of `size` leaves. Valid when seq < size;
 * for seq >= size the path is empty, because no real path exists.
 */
export async function makeCase(size: number, seq: number): Promise<RevisionCase> {
  const tree = LEAVES.slice(0, size);
  const leaf = toHex(LEAVES[seq] as Uint8Array);
  const path = seq < size ? (await inclusionPath(seq, tree)).map(toHex) : [];
  return {
    revision: { canonical: PREIMAGES[seq] as PreimageInput, leaf_hash: leaf, seq },
    inclusion: { leaf_index: seq, tree_size: size, leaf_hash: leaf, path },
    digest: { root: toHex(await mth(tree)), tree_size: size, tip_seq: size - 1 },
  };
}

function copy(c: RevisionCase): RevisionCase {
  return structuredClone(c);
}

/** Flips the lowest bit of the first hex digit; the result is still 64 hex characters. */
export function flipHex(hex: string): string {
  const first = Number.parseInt(hex.slice(0, 1), 16) ^ 1;
  return first.toString(16) + hex.slice(1);
}

const upper = (c: RevisionCase): RevisionCase => {
  const u = copy(c);
  u.revision.leaf_hash = u.revision.leaf_hash.toUpperCase();
  u.inclusion.leaf_hash = u.inclusion.leaf_hash.toUpperCase();
  u.inclusion.path = u.inclusion.path.map((h) => h.toUpperCase());
  u.digest.root = u.digest.root.toUpperCase();
  return u;
};

const base = await makeCase(7, 3);

function row(name: string, expected: ExpectedPart, edit: (c: RevisionCase) => RevisionCase): Row {
  return { name, expected, value: edit(copy(base)) };
}

export const ROWS: Row[] = [
  row("valid proof, tree of 7", null, (c) => c),
  row("all hashes in upper case", null, upper),
  {
    name: "revision leaf in upper case only",
    expected: null,
    value: ((c) => {
      c.revision.leaf_hash = c.revision.leaf_hash.toUpperCase();
      return c;
    })(copy(base)),
  },
  row("digest root in upper case only", null, (c) => {
    c.digest.root = c.digest.root.toUpperCase();
    return c;
  }),
  row("path nodes in upper case only", null, (c) => {
    c.inclusion.path = c.inclusion.path.map((h) => h.toUpperCase());
    return c;
  }),
  { name: "tree of 1, leaf 0, empty path", expected: null, value: await makeCase(1, 0) },
  { name: "tree of 2, leaf 1", expected: null, value: await makeCase(2, 1) },
  { name: "tree size 0 (leaf 0)", expected: "leaf", value: await makeCase(0, 0) },
  { name: "tree of 1, leaf index 1 (beyond)", expected: "leaf", value: await makeCase(1, 1) },
  { name: "tree of 7, leaf index 7 (at the size)", expected: "leaf", value: await makeCase(7, 7) },
  { name: "tree of 7, leaf index 9 (beyond)", expected: "leaf", value: await makeCase(7, 9) },
  row("proof leaf_index differs from seq", "leaf", (c) => {
    c.inclusion.leaf_index = 2;
    return c;
  }),
  row("content changed after hashing", "leaf", (c) => {
    (c.revision.canonical as { data: unknown }).data = { n: 99 };
    return c;
  }),
  row("revision leaf differs from proof leaf", "leaf", (c) => {
    c.inclusion.leaf_hash = flipHex(c.inclusion.leaf_hash);
    return c;
  }),
  row("revision leaf is not hex", "leaf", (c) => {
    c.revision.leaf_hash = "zz".repeat(32);
    return c;
  }),
  row("proof tree_size differs from digest", "root", (c) => {
    c.inclusion.tree_size = 8;
    return c;
  }),
  row("one path node flipped", "root", (c) => {
    c.inclusion.path[1] = flipHex(c.inclusion.path[1] as string);
    return c;
  }),
  row("digest root flipped", "root", (c) => {
    c.digest.root = flipHex(c.digest.root);
    return c;
  }),
  row("digest root is not hex", "root", (c) => {
    c.digest.root = `${"xyz".repeat(21)}x`;
    return c;
  }),
  row("path node is not hex", "path", (c) => {
    c.inclusion.path[0] = "zz".repeat(32);
    return c;
  }),
  row("path node is too short", "path", (c) => {
    c.inclusion.path[0] = (c.inclusion.path[0] as string).slice(2);
    return c;
  }),
];
