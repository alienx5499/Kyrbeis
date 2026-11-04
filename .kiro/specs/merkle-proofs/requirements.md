# Requirements Document

## Introduction

This feature adds the Merkle tree to Kyrbeis. It creates the crate `kyrbeis-ledger` with one pure domain module, `domain::merkle`, and adds Merkle vectors to `skeleton/vectors/vectors.json`. The module builds the RFC 6962 tree over leaf hashes in journal order, computes the root for any prefix of the journal, generates inclusion proofs and consistency proofs, verifies both kinds of proof without rebuilding the tree, and keeps a frontier (the right edge of the tree) so that a later commit can extend the tree without reading every leaf.

A root and a tree size are the `root` and `tree_size` fields of a digest. The `tip_seq` field, the journal, the database, anchoring and verification of stored data are out of scope. This feature has no journal, no database, no input or output, no async code and no other modules.

The module can only help detect tampering. A proof that checks out against a digest shows the revision is in the journal that produced that digest. It does not prevent anyone from rewriting history. Once a digest is confirmed by an anchor, a rewrite of the covered history cannot go without being detected.

The rules below extend the fixed hashing rules in `.kiro/steering/hashing.md`. The module hashes only through `leaf_hash`, `node_hash` and `empty_root` from `kyrbeis-hash` (see `.kiro/specs/hashing-kernel/design.md`).

## Glossary

- **Merkle_Module**: The `domain::merkle` module of the crate `kyrbeis-ledger`, in `skeleton/crates/kyrbeis-ledger`.
- **Hash**: The type alias `Hash = [u8; 32]`.
- **Leaf_Hash**: The 32-byte output of `kyrbeis_hash::leaf_hash`. One leaf hash stands for one revision.
- **Hash_Kernel**: The crate `kyrbeis-hash`, providing `leaf_hash`, `node_hash` and `empty_root`.
- **Merkle_Tree**: The struct `MerkleTree`, which owns all leaf hashes in journal order.
- **Tree_Size**: The number of leaves a root, proof or frontier covers. A Tree_Size of n covers the first n leaves.
- **Root**: The Hash at the top of the tree over the first n leaves. A Root and a Tree_Size are the `root` and `tree_size` of a digest.
- **Split_Point**: For n leaves with n greater than 1, the largest power of two strictly less than n. Called k in the rules.
- **Frontier**: The struct `Frontier`. It holds the roots of the perfect subtrees that make up a tree, one per set bit of the Tree_Size, largest first. That list is the edge.
- **Inclusion_Proof**: The struct `InclusionProof { leaf_index: u64, tree_size: u64, path: Vec<Hash> }`. It shows that a leaf is in the journal for a given Tree_Size.
- **Consistency_Proof**: The struct `ConsistencyProof { old_size: u64, new_size: u64, path: Vec<Hash> }`. It shows that the journal at new_size still contains the journal at old_size.
- **Path**: The `path` field of a proof, a list of Hash values.
- **MerkleError**: The enum with exactly the variants `IndexOutOfRange`, `SizeOutOfRange`, `InvalidRange` and `InvalidFrontier`.
- **Verifier**: The free functions `verify_inclusion(leaf_hash, proof, root) -> bool` and `verify_consistency(old_root, new_root, proof) -> bool`.
- **Vector_Generator**: The Node.js script `skeleton/vectors/generate.mjs`, which uses only built-in modules and never calls Rust.
- **Merkle_Vectors**: The `merkle` section of `skeleton/vectors/vectors.json`.
- **Test_Leaves**: The seven Leaf_Hash values `leaf_hash` of the plain ASCII bytes of the strings `leaf-0` to `leaf-6`, with no JSON around the bytes.
- **RFC_6962_PATH** and **RFC_6962_SUBPROOF**: The PATH and SUBPROOF algorithms of RFC 6962 sections 2.1.1 and 2.1.2.
- **RFC_9162_Verification**: The iterative inclusion and consistency verification algorithms of RFC 9162 sections 2.1.3.2 and 2.1.4.2.

## Requirements

### MRK-1: Tree root

**User Story:** As a ledger developer, I want the root of the first n leaves to be fixed by one rule, so that every digest computed now or later and in any language is the same.

#### Acceptance Criteria

1. WHEN the Merkle_Tree holds zero leaves, THE Merkle_Module SHALL return `empty_root()` as the Root.
2. WHEN the Merkle_Tree holds exactly one leaf, THE Merkle_Module SHALL return that Leaf_Hash itself as the Root, without hashing it again.
3. WHEN the Merkle_Tree holds n leaves with n greater than 1, THE Merkle_Module SHALL return `node_hash(root of the first k leaves, root of the remaining n - k leaves)` as the Root, where k is the Split_Point of n.
4. WHEN `root_at(size)` is called with size from 0 up to and including the number of leaves, THE Merkle_Module SHALL return the Root of the first `size` leaves, and `root_at(0)` SHALL equal `empty_root()`.
5. IF `root_at(size)` is called with size greater than the number of leaves, THEN THE Merkle_Module SHALL return `MerkleError::SizeOutOfRange`, and THE Merkle_Tree SHALL keep its leaves and Root unchanged.
6. THE Merkle_Tree SHALL return the same Root from `from_leaves` with a list of leaves as from `new` followed by `push` of each leaf in order.
7. THE Merkle_Tree SHALL return `size()` equal to the number of leaves it holds, as a `u64`.
8. FOR ALL leaf lists of 1 to 300 leaves, and for every one of the 256 bits of every Leaf_Hash in the list, flipping that bit SHALL produce a different Root, checked over at least 256 generated cases (proves MRK-1).
9. THE test suite SHALL include one test asserting that the Root of zero leaves equals `empty_root()` and one test asserting that the Root of a single leaf equals that Leaf_Hash byte for byte.

### MRK-2: Proof generation and verification algorithms

**User Story:** As a ledger developer, I want proofs generated and checked by the published RFC algorithms, so that an auditor can check them without trusting Kyrbeis code and without rebuilding the tree.

#### Acceptance Criteria

1. WHEN `inclusion_proof(leaf_index, tree_size)` is called with `leaf_index` less than `tree_size` and `tree_size` at most the number of leaves, THE Merkle_Tree SHALL build the Path with RFC_6962_PATH and return an Inclusion_Proof carrying the given `leaf_index` and `tree_size`.
2. WHEN `consistency_proof(old_size, new_size)` is called with `old_size` at least 1, `old_size` at most `new_size`, and `new_size` at most the number of leaves, THE Merkle_Tree SHALL build the Path with RFC_6962_SUBPROOF and return a Consistency_Proof carrying the given `old_size` and `new_size`.
3. WHEN `verify_inclusion(leaf_hash, proof, root)` is called, THE Verifier SHALL recompute a root from the leaf hash and the proof Path with RFC_9162_Verification for inclusion, using only those three arguments. THE Verifier SHALL return true only if the recomputed root equals the given root, and false otherwise.
4. WHEN `verify_consistency(old_root, new_root, proof)` is called, THE Verifier SHALL check the proof Path with RFC_9162_Verification for consistency, using only those three arguments. THE Verifier SHALL return true only if the Path reproduces both the given old root and the given new root, and false otherwise.
5. THE Verifier SHALL combine hashes only through `node_hash`, SHALL take no Merkle_Tree or leaf list as an argument, and SHALL NOT rebuild the tree from leaves.
6. FOR ALL tree sizes from 1 to 300 and every leaf index below the tree size, `verify_inclusion` SHALL return true for the generated Inclusion_Proof, the Leaf_Hash at that index and the Root at that tree size (proves MRK-2).
7. FOR ALL tree sizes from 2 to 300 and every other leaf index below the tree size whose Leaf_Hash differs from the first, `verify_inclusion` SHALL return false when given the Leaf_Hash of the other index with the proof for the first index (proves MRK-2).
8. FOR ALL pairs of sizes with old_size at least 1 and old_size at most new_size at most 300, including old_size equal to new_size, `verify_consistency` SHALL return true for the generated Consistency_Proof, the Root at old_size and the Root at new_size (proves MRK-2).
9. FOR ALL pairs of sizes with old_size at least 1 and old_size at most new_size at most 300, and every leaf index inside old_size, `verify_consistency` SHALL return false when given the original proof, the original Root at new_size and the Root of an old prefix in which one bit of that one leaf was flipped (proves MRK-2).
10. FOR ALL tree sizes from 1 to 300 and every leaf index below the tree size, THE Inclusion_Proof Path length SHALL be at most ceil(log2(tree_size)), so that a tree size of 1 gives an empty Path (proves MRK-2).
11. WHEN `old_size` equals `new_size`, THE Merkle_Tree SHALL return a Consistency_Proof with an empty Path.
12. THE property tests for criteria 6 to 10 SHALL run at least 256 cases with generated leaf contents, and SHALL name MRK-2 in each test (proves MRK-2).

### MRK-3: Errors when generating roots and proofs

**User Story:** As a ledger developer, I want every bad argument to proof generation to produce a named error, so that the caller can tell a wrong index from a wrong size.

#### Acceptance Criteria

1. IF `leaf_index` is greater than or equal to `tree_size` in `inclusion_proof`, including when `tree_size` is zero, THEN THE Merkle_Tree SHALL return `MerkleError::IndexOutOfRange` and SHALL NOT return an Inclusion_Proof.
2. IF `leaf_index` is less than `tree_size` and `tree_size` is greater than the number of leaves in `inclusion_proof`, THEN THE Merkle_Tree SHALL return `MerkleError::SizeOutOfRange` and SHALL NOT return an Inclusion_Proof.
3. IF `old_size` is zero in `consistency_proof`, THEN THE Merkle_Tree SHALL return `MerkleError::InvalidRange` and SHALL NOT return a Consistency_Proof.
4. IF `old_size` is greater than `new_size` in `consistency_proof`, THEN THE Merkle_Tree SHALL return `MerkleError::InvalidRange` and SHALL NOT return a Consistency_Proof.
5. IF `old_size` is at least 1, `old_size` is at most `new_size`, and `new_size` is greater than the number of leaves in `consistency_proof`, THEN THE Merkle_Tree SHALL return `MerkleError::SizeOutOfRange` and SHALL NOT return a Consistency_Proof.
6. IF `size` is greater than the number of leaves in `root_at`, THEN THE Merkle_Tree SHALL return `MerkleError::SizeOutOfRange` and SHALL NOT return a Root. A `size` of zero or a `size` equal to the number of leaves is valid and SHALL NOT return an error.
7. IF an argument fails a check on the arguments alone (`IndexOutOfRange` or `InvalidRange`) and the arguments also exceed the number of leaves, THEN THE Merkle_Tree SHALL return the argument error, so that the result does not depend on how many leaves the tree currently holds. For example, `inclusion_proof(5, 3)` on a tree of 2 leaves SHALL return `MerkleError::IndexOutOfRange`, and `consistency_proof(0, 9)` on a tree of 2 leaves SHALL return `MerkleError::InvalidRange`.
8. THE MerkleError SHALL implement `Display` and `std::error::Error` by hand, without a derive macro or an error-handling crate.
9. THE test suite SHALL show every error case in this requirement, each with an input that triggers only that error, and SHALL include these boundary inputs on a tree of n leaves:
   - `inclusion_proof(leaf_index, tree_size)` with `leaf_index` equal to `tree_size`.
   - `inclusion_proof` with `tree_size` equal to n + 1 and `leaf_index` less than `tree_size`.
   - `consistency_proof(0, new_size)` with `new_size` at most n.
   - `consistency_proof` with `old_size` equal to `new_size` + 1.
   - `consistency_proof` with `new_size` equal to n + 1 and `old_size` at most `new_size`.
   - `root_at(n + 1)`.

   The test suite SHALL also show the two precedence examples in criterion 7.
10. FOR ALL leaf counts from 0 to 40 and all argument values from 0 to 45 passed to `inclusion_proof`, `consistency_proof` and `root_at`, THE Merkle_Tree SHALL return the error named by criteria 1 to 7, or a successful result when no criterion applies. For every argument pair, the `IndexOutOfRange` or `InvalidRange` outcome SHALL be identical across all leaf counts (proves MRK-3).
11. THE MerkleError SHALL produce a non-empty `Display` text for each of its four variants, and no two variants SHALL produce the same text.

### MRK-4: Verification returns false, never panics

**User Story:** As an auditor, I want checking a proof to give a plain yes or no for any input, so that a damaged or forged proof is reported as not verified and never crashes the checker.

#### Acceptance Criteria

1. THE Verifier SHALL return a `bool` and SHALL NOT return an error or panic for any input, including any `tree_size`, `leaf_index`, `old_size` or `new_size` from 0 to `u64::MAX`, any Path length from 0 to 1,000 hashes, and any 32-byte hash values.
2. IF the `tree_size` of an Inclusion_Proof is zero, THEN THE Verifier SHALL return false.
3. IF the `leaf_index` of an Inclusion_Proof is greater than or equal to its `tree_size`, THEN THE Verifier SHALL return false.
4. IF the number of hashes in the Path of an Inclusion_Proof or Consistency_Proof differs from the number that the RFC 9162 verification algorithm consumes for the proof's sizes (and, for an Inclusion_Proof, its `leaf_index`), THEN THE Verifier SHALL return false.
5. IF the `old_size` of a Consistency_Proof is zero, THEN THE Verifier SHALL return false.
6. IF the `old_size` of a Consistency_Proof is greater than its `new_size`, THEN THE Verifier SHALL return false.
7. IF the root computed from the Leaf_Hash, the `leaf_index`, the `tree_size` and the Path of an Inclusion_Proof is not byte-for-byte equal to the given root, THEN THE Verifier SHALL return false.
8. IF the old root or the new root computed from the Path and the sizes of a Consistency_Proof is not byte-for-byte equal to the given old root or the given new root respectively, THEN THE Verifier SHALL return false.
9. WHEN a Consistency_Proof has equal `old_size` and `new_size` (both at least 1) and an empty Path, THE Verifier SHALL return true if the old root equals the new root byte for byte, and false otherwise.
10. WHEN a Consistency_Proof has equal `old_size` and `new_size` and a non-empty Path, THE Verifier SHALL return false.
11. THE test suite SHALL show `verify_consistency` returning true for equal roots and false for unequal roots, with equal sizes (at least 1) and an empty Path.
12. THE test suite SHALL show `verify_inclusion` returning false for each of these changes to an otherwise valid proof, for every `leaf_index` in trees of `tree_size` 1 to 64: a wrong Leaf_Hash, a `leaf_index` equal to `tree_size`, a Path with one extra hash appended, and a wrong root. For every proof with a non-empty Path, it SHALL also show false for a Path with its last hash removed and for one flipped bit in a single Path hash, at every Path position.
13. THE test suite SHALL show `verify_consistency` returning false for a proof whose `old_size` is greater than its `new_size`, and for a proof whose `old_size` is zero.
14. THE test suite SHALL include a property test of at least 256 cases that calls `verify_inclusion` and `verify_consistency` with arbitrary sizes (including 0 and `u64::MAX`), arbitrary indices and Paths of 0 to 1,000 arbitrary hashes, and SHALL show that every call returns a `bool` without panicking.

### MRK-5: Frontier

**User Story:** As a ledger developer, I want the right edge of the tree to be enough to extend the tree and compute its root, so that a commit never has to read every leaf.

#### Acceptance Criteria

1. THE Frontier SHALL hold its size (a non-negative integer count of leaves) and its edge, where the edge is the list of 32-byte roots of the perfect subtrees that make up the tree, one per set bit of the size, ordered from the largest subtree to the smallest.
2. WHEN `Frontier::empty()` is called, THE Frontier SHALL have size zero, an empty edge and `empty_root()` as its root.
3. WHEN `Frontier::push(leaf_hash)` is called with a 32-byte leaf hash, THE Frontier SHALL increase its size by exactly one and update its edge so that the new root equals the Root of the tree with that leaf appended.
4. WHEN `Frontier::edge()` is called, THE Frontier SHALL return the edge hashes, largest subtree first, with a length equal to the number of set bits in its size.
5. WHEN `Frontier::from_parts(size, hashes)` is called with a number of hashes equal to the number of set bits in `size`, THE Frontier SHALL return a Frontier with that size and that edge, including the case of size zero with an empty list of hashes.
6. IF the number of hashes passed to `Frontier::from_parts` does not equal the number of set bits in `size`, THEN THE Frontier SHALL return `MerkleError::InvalidFrontier` and SHALL NOT return a Frontier.
7. WHEN `MerkleTree::frontier()` is called, THE Merkle_Tree SHALL return the Frontier for its current size, whose edge equals the roots of the perfect subtrees of that tree, and SHALL leave the tree unchanged.
8. FOR ALL tree sizes from 1 to 300, THE Frontier root SHALL equal the Merkle_Tree Root at that size, both when the Frontier is built by `push` and when it is rebuilt with `from_parts` from its own size and edge (proves MRK-5).
9. THE test suite SHALL show `from_parts` returning `MerkleError::InvalidFrontier` for a list with one hash fewer than the number of set bits in `size` and for a list with one hash more than the number of set bits in `size`, using at least one size greater than zero for the "too few" case.
10. THE Frontier SHALL NOT offer `inclusion_proof` or `consistency_proof` in its public API, because the edge does not hold the hashes inside each perfect subtree that those proofs need.
11. WHEN `Frontier::root()` is called on a Frontier of size greater than zero, THE Frontier SHALL return the 32-byte hash obtained by folding the edge from the smallest subtree upward with `node_hash` (right-to-left, the smaller subtree as the right child), which equals the RFC 6962 root for that size.
12. WHEN `Frontier::root()` is called on a Frontier of size one, THE Frontier SHALL return the single edge hash unchanged, without applying `node_hash`.

### MRK-6: Implementation, structure and test constraints

**User Story:** As a maintainer, I want the module to stay small, pure and hashed only through the kernel, so that it can be audited and the fixed hashing rules cannot be bypassed.

#### Acceptance Criteria

1. THE Merkle_Module SHALL compute hashes only through `leaf_hash`, `node_hash` and `empty_root` of the Hash_Kernel, and SHALL NOT reference `sha2`, `Sha256`, `std::hash::Hasher` or any other hashing function or crate.
2. WHEN building subtrees, roots or proofs, THE Merkle_Module SHALL read the stored leaf vector through slices and SHALL NOT create a second copy of the leaves, meaning no `clone`, `to_vec` or collection of leaves into a new `Vec` for these operations.
3. THE Merkle_Module SHALL NOT call `unwrap` or `expect` in code outside `#[cfg(test)]` modules and the `tests/` directory, SHALL NOT use `unsafe`, and SHALL NOT use `f32` or `f64`.
4. THE Merkle_Module SHALL NOT access files, the network, the console, the clock, the environment or a random source, SHALL NOT contain `async` or `await`, and SHALL NOT declare `static mut` or any `static` with interior mutability (such as `Mutex`, `OnceLock` or atomics).
5. THE crate `kyrbeis-ledger` SHALL list `kyrbeis-hash` by path as its only production dependency, and SHALL list `proptest`, `hex` and `serde_json` as its only development dependencies.
6. THE crate `kyrbeis-ledger` SHALL contain exactly these files: `Cargo.toml`, `src/lib.rs`, `src/domain/mod.rs`, `src/domain/merkle/mod.rs`, `src/domain/merkle/tree.rs`, `src/domain/merkle/frontier.rs`, `src/domain/merkle/verify.rs`, `src/domain/merkle/error.rs`, `tests/merkle_vectors.rs`, `tests/merkle_rules.rs`, `tests/merkle_proof_rules.rs`, `tests/merkle_properties.rs`, `tests/merkle_more_properties.rs`, `tests/merkle_sweeps.rs` and the regression files under `tests/regressions/`.
7. THE files `src/lib.rs` and `src/domain/merkle/mod.rs` SHALL contain only module declarations, `pub use` re-exports, comments and attributes, and no function, type, constant or test.
8. THE Merkle_Module SHALL export `Hash`, `MerkleTree`, `Frontier`, `InclusionProof`, `ConsistencyProof`, `MerkleError`, `verify_inclusion` and `verify_consistency` from the crate root of `kyrbeis-ledger` with the names and signatures given in the Glossary.
9. THE crate `kyrbeis-ledger` SHALL contain no file of more than 300 lines, counting every file in the crate including tests and regression files.
10. THE test suite SHALL run each property test with at least 256 cases, and SHALL draw tree sizes from 1 to 300 inclusive in every property that takes a tree size, except where a property needs other sizes by design: Property 1 also checks every prefix size from 0 to n, and Properties 7 and 10 draw arbitrary sizes up to `u64::MAX`.
11. THE test suite SHALL place a comment of the form `// proves MRK-<n>` naming the requirement proved on the line directly above each property test.
12. WHEN a test is added, THE test SHALL be written and run against the code without its implementation, and that run SHALL show the test failing, before the implementation is written.
13. WHEN `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` run, THE commands SHALL each exit with status 0, report zero failed tests, and report zero warnings.
14. IF a property test fails, THEN THE test suite SHALL write the failing seed to a file under `tests/regressions/` and report the run as failed.

### MRK-7: Merkle vectors

**User Story:** As a cross-platform developer, I want independent Merkle vectors, so that the Rust and TypeScript implementations can be checked against the same values written by code that does not share any Rust.

#### Acceptance Criteria

1. THE Vector_Generator SHALL add a `merkle` section to `skeleton/vectors/vectors.json`, written by its own Node.js code using only the built-in `crypto` module, without calling Rust, Cargo or any Rust-built binary.
2. THE Merkle_Vectors SHALL hold the seven Test_Leaves, in order from Leaf 0 to Leaf 6, each with its input string and its Leaf_Hash (computed over the UTF-8 bytes of the input string) as 64 lowercase hex characters.
3. THE Merkle_Vectors SHALL hold the Root, as 64 lowercase hex characters, for each of the seven tree sizes 1, 2, 3, 4, 5, 6 and 7.
4. THE Merkle_Vectors SHALL hold exactly two inclusion proofs: one for index 3 at size 7 and one for index 6 at size 7.
5. THE Merkle_Vectors SHALL hold exactly two consistency proofs: one from size 4 to size 7 and one from size 3 to size 7.
6. THE Merkle_Vectors SHALL store, for each inclusion proof, the keys `leaf_index`, `tree_size`, `path` and `root`, and for each consistency proof, the keys `old_size`, `new_size`, `path`, `old_root` and `new_root`, with every Path hash and every root as 64 lowercase hex characters.
7. THE Test_Leaves SHALL give Leaf 0 a hash whose first 8 hex characters are `305df59f`.
8. THE Merkle_Vectors SHALL give the Root at size 2 a hash whose first 8 hex characters are `60a53eed`, the Root at size 4 `bdd1c5ff` and the Root at size 7 `0b007fb9`.
9. THE Merkle_Vectors SHALL give the inclusion Path for index 3 at size 7 exactly three hashes, whose first 8 hex characters are `fca89f57`, `60a53eed` and `8eae6bd3` in that order.
10. THE Merkle_Vectors SHALL give the inclusion Path for index 6 at size 7 exactly two hashes, whose first 8 hex characters are `985bb5d3` and `bdd1c5ff` in that order.
11. THE Merkle_Vectors SHALL give the consistency Path from 4 to 7 exactly one hash, whose first 8 hex characters are `8eae6bd3`.
12. THE Merkle_Vectors SHALL give the consistency Path from 3 to 7 exactly four hashes, whose first 8 hex characters are `fca89f57`, `f7683632`, `60a53eed` and `8eae6bd3` in that order.
13. IF the Merkle_Module produces a value whose first 8 hex characters differ from the expected prefix given in criteria 7 to 12, THEN THE test suite SHALL fail and report the name of the differing value.
14. THE expected prefixes in criteria 7 to 12 SHALL NOT be changed to match the output of the Merkle_Module; WHERE a prefix and the code disagree, THE code SHALL be treated as wrong.
15. WHEN the Vector_Generator runs after this feature is added, THE existing sections of `vectors.json` SHALL keep every existing value, and `git diff` SHALL show zero changed lines and zero removed lines, only added Merkle_Vectors lines.
16. WHEN the Vector_Generator runs twice without code changes, THE second run SHALL produce a `vectors.json` that is byte-identical to the file produced by the first run.
17. IF the Vector_Generator cannot write `vectors.json`, THEN THE Vector_Generator SHALL exit with a non-zero status, print an error indicating the write failure, and leave the existing `vectors.json` content unchanged.
18. WHEN `tests/merkle_vectors.rs` runs, THE test file SHALL check that every Test_Leaf hash, every Root and every proof Path equals the corresponding vector value exactly, comparing all 64 hex characters.
19. WHEN `tests/merkle_vectors.rs` runs, THE test file SHALL check that each vector inclusion proof verifies against its stored `root`, and that each vector consistency proof verifies against its stored `old_root` and `new_root`.
20. IF a vector value or a vector proof check fails in `tests/merkle_vectors.rs`, THEN THE test file SHALL fail and report which vector failed, using the Test_Leaf index, tree size, or proof sizes and indices.
21. WHEN `tests/merkle_vectors.rs` runs, THE test file SHALL rebuild each of the seven Test_Leaves from its input string with `leaf_hash` and SHALL check the result against the vector hash.
