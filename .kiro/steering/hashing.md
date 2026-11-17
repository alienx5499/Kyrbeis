---
inclusion: fileMatch
fileMatchPattern: ["skeleton/crates/kyrbeis-hash/**", "skeleton/crates/kyrbeis-ledger/src/domain/**", "skeleton/packages/hash/**", "skeleton/vectors/**"]
---
# Hashing rules (never invent crypto)

These rules are fixed from the first revision; changing any of them invalidates every digest and anchor ever made.

- SHA-256 only. Leaf = SHA-256(0x00 || JCS(preimage)). Node = SHA-256(0x01 || left || right). RFC 6962 split: left subtree is the largest power of two strictly less than n. Empty tree = SHA-256 of the empty string.
- Preimage object fields, exactly: v, ledger, seq, block_height, table, document_id, version, op, meta{actor, reason, at}, data.
- One RFC 6962 tree over every revision in journal order; blocks group revisions for commit but are not separate trees. A revision's position is fixed by its journal sequence number, so the journal is never reordered or compacted.
- RFC 8785 canonical JSON, strings NFC-normalised, object keys compared by UTF-16 code units, no floats, integers below 2^53.
- Money is integer paisa as a decimal string (`"11800000"` for Rs 1,18,000.00); tax rates are integer basis points.
- Every change here must keep `skeleton/vectors/vectors.json` passing in both Rust and TypeScript.

#[[file:skeleton/vectors/vectors.json]]