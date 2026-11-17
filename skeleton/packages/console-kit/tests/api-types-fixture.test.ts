// proves H11.2
import { describe, expect, it } from "vitest";
import type { DigestJson, HeadJson, InclusionJson, RevisionJson } from "../src/api-types.js";
import { loadFixture } from "./support/fixtures.js";

// Each literal must list every key of its type, and no other key.
const REVISION_KEYS = {
  seq: 0,
  table: 0,
  document_id: 0,
  version: 0,
  deleted: 0,
  superseded: 0,
  leaf_hash: 0,
  canonical: 0,
} satisfies Record<keyof RevisionJson, 0>;
const DIGEST_KEYS = {
  id: 0,
  tip_seq: 0,
  tree_size: 0,
  root: 0,
  issued_at: 0,
} satisfies Record<keyof DigestJson, 0>;
const INCLUSION_KEYS = {
  leaf_index: 0,
  tree_size: 0,
  leaf_hash: 0,
  path: 0,
} satisfies Record<keyof InclusionJson, 0>;
const HEAD_KEYS = {
  version: 0,
  seq: 0,
  leaf_hash: 0,
  inclusion: 0,
} satisfies Record<keyof HeadJson, 0>;

const sorted = (o: object) => Object.keys(o).sort();

describe("api types", () => {
  it("api_types_match_rust_json_fixture", () => {
    const history = loadFixture("history") as object[];
    expect(history.length).toBeGreaterThan(0);
    for (const revision of history) {
      expect(sorted(revision)).toEqual(sorted(REVISION_KEYS));
    }
    expect(sorted(loadFixture("document") as object)).toEqual(sorted(REVISION_KEYS));
    const digests = loadFixture("digests") as object[];
    expect(digests.length).toBeGreaterThan(0);
    for (const digest of digests) {
      expect(sorted(digest)).toEqual(sorted(DIGEST_KEYS));
    }
    expect(sorted(loadFixture("inclusion") as object)).toEqual(sorted(INCLUSION_KEYS));
    const head = loadFixture("head") as { inclusion: object };
    expect(sorted(head)).toEqual(sorted(HEAD_KEYS));
    expect(sorted(head.inclusion)).toEqual(sorted(INCLUSION_KEYS));
  });
});
