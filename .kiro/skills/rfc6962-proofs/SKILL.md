---
name: rfc6962-proofs
description: Use when you build, check or debug Merkle roots, inclusion proofs or consistency proofs in the Kyrbeis ledger, or when a vector in skeleton/vectors/vectors.json fails in Rust or TypeScript.
---

# RFC 6962 proofs in Kyrbeis

Kyrbeis keeps one Merkle tree per ledger over every revision in the journal. A digest names the tree by `tip_seq`, `tree_size` and `root`. A proof lets a reader check a claim about that tree without trusting the database.

The fixed hashing rules live in [.kiro/steering/hashing.md](../../steering/hashing.md). Read them first and do not restate or change them here. Any change to them breaks every stored digest and anchor.

## Where the code is

- Tree and proof builders: `skeleton/crates/kyrbeis-ledger/src/domain/merkle/tree.rs`
- Verifiers that need no tree: `skeleton/crates/kyrbeis-ledger/src/domain/merkle/verify.rs`
- Running edge of the tree, for appends: `skeleton/crates/kyrbeis-ledger/src/domain/merkle/frontier.rs`
- Leaf and node hashing: `skeleton/crates/kyrbeis-hash`
- TypeScript twin: `skeleton/packages/hash`
- Shared test data: `skeleton/vectors/vectors.json`

## Two kinds of proof

An inclusion proof says one revision is in the journal at a given tree size. It holds the leaf index, the tree size and a path of sibling hashes. The verifier hashes the leaf up the path and compares the result with a stored root.

A consistency proof says a later tree still contains an earlier tree, so nothing before the earlier tip was changed or removed. It holds the old size, the new size and a path. The verifier rebuilds both roots from the path and compares each with a stored root.

## How the Rust code behaves

- `MerkleTree::inclusion_proof(leaf_index, tree_size)` returns `IndexOutOfRange` when the index is not below the size, then `SizeOutOfRange` when the size is beyond the leaves held.
- `MerkleTree::consistency_proof(old_size, new_size)` returns `InvalidRange` when the old size is 0 or above the new size, then `SizeOutOfRange`. Equal sizes give an empty path.
- `verify_inclusion` and `verify_consistency` return a plain `bool`. They return false for every malformed input and never panic. A path longer than 65 hashes is refused.
- The verifiers use only their arguments. They never see the tree, so a reader with a digest and a proof can run them alone.

## Vectors

`skeleton/vectors/vectors.json` has these groups: `merkle` (with `leaves`, `roots`, `inclusion_proofs`, `consistency_proofs`), `leaf_tests`, `node_test`, `empty_root` and `reject_tests`. The `merkle` leaves are the inputs `leaf-0` to `leaf-6`, and `roots` lists the root for each tree size.

Both languages must pass the same file. When you touch hashing or proof code:

1. Write a failing test first, in Rust and in TypeScript if both are affected.
2. Run `cargo test -p kyrbeis-ledger` and `pnpm -C skeleton/packages/hash test`.
3. Do not edit a vector to make a test pass. A changed vector means a changed digest, which needs its own spec.

## Wording

Say "ledger height" for the position of a block in a ledger. This is never the same thing as an anchor height, which is a Bitcoin block. A proof that checks out shows the revision was in the journal at that digest. It does not show the digest was anchored; for that see the `opentimestamps` skill.
