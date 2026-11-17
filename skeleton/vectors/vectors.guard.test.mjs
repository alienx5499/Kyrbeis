// Guard for skeleton/vectors/vectors.json (H10.1, H10.2, H10.3).
// Old entries must never change; the new entries must exist. Run: pnpm test:vectors
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import { test } from "node:test";

const file = new URL("./vectors.json", import.meta.url);
const vectors = JSON.parse(fs.readFileSync(file, "utf8"));

const sha = (value) => crypto.createHash("sha256").update(JSON.stringify(value)).digest("hex");

// SHA-256 of the JSON text of each original entry, as the generator first wrote it.
const PINS = {
  leaf_tests: [
    "7624e1b0ef2e457025c550a82d59e0be17e04cfc5b4b533997476c798d440014",
    "cde2ff036bf66d7af019dbd51ff366e5ef362f71458b864b7fb451024998f872",
    "eb3e344548a7c48e82dba92eb63c941964daa579e8a6a24960fb25b2ddc48232",
    "4742da917a257e4ba1605f137beda70500d09202653b11d546b8909063413b8e",
  ],
  node_test: "502d33e7f6a1b6e8139e5e8066b862003452c25b31004391c08054771c08efb8",
  empty_root: "b4b16dad390bac4c7ce42014c594fa668910b49ec1b7771a17891c187d71e0ab",
  reject_tests: [
    "03f789c2aed24951c1c3551f85c3a59d6c3509f98312deb3decab61bd4edb5f3",
    "deb7238dbcb99317aba25567dcbc0e4f6c13d1f7cfb2cc77513658cb19e973f3",
  ],
};

const NEW_LEAF_NAMES = [
  "nfc-normalised-keys",
  "utf16-key-order",
  "max-safe-integer",
  "negative-integers",
  "empty-and-nested",
  "string-escapes",
];

const NEW_REJECT_CODES = {
  "invalid-document-id": "InvalidDocumentId",
  "data-on-delete": "DataOnDelete",
  "missing-data-on-put": "MissingDataOnPut",
  "duplicate-key-after-nfc": "DuplicateKeyAfterNormalization",
  "invalid-string": "InvalidString",
};

test("old leaf_tests are unchanged and still first (H10.1)", () => {
  PINS.leaf_tests.forEach((pin, i) => assert.equal(sha(vectors.leaf_tests[i]), pin, `leaf ${i}`));
});

test("old node, empty root and reject_tests are unchanged and still first (H10.1)", () => {
  assert.equal(sha(vectors.node_test), PINS.node_test);
  assert.equal(sha(vectors.empty_root), PINS.empty_root);
  PINS.reject_tests.forEach((pin, i) =>
    assert.equal(sha(vectors.reject_tests[i]), pin, `reject ${i}`),
  );
});

test("new leaf vectors exist, after the old ones (H10.2)", () => {
  const names = vectors.leaf_tests.slice(PINS.leaf_tests.length).map((v) => v.name);
  assert.deepEqual(names, NEW_LEAF_NAMES);
});

test("one reject vector per HashError code; InvalidString is TypeScript only (H10.3)", () => {
  const added = vectors.reject_tests.slice(PINS.reject_tests.length);
  assert.deepEqual(
    Object.fromEntries(added.map((v) => [v.name, v.expected_error])),
    NEW_REJECT_CODES,
  );
  const codes = new Set(vectors.reject_tests.map((v) => v.expected_error));
  assert.equal(codes.size, 7, "seven distinct codes in all");
  for (const v of vectors.reject_tests) {
    assert.equal(v.only, v.expected_error === "InvalidString" ? "ts" : undefined, v.name);
  }
});

test("old entries carry no new optional fields (H10.1)", () => {
  for (const v of [...vectors.leaf_tests.slice(0, 4), ...vectors.reject_tests.slice(0, 2)]) {
    assert.equal("only" in v, false, v.name);
    assert.equal("group" in v, false, v.name);
  }
});
