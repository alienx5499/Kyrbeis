# Implementation Plan: Merkle Proofs

## Overview

Build the pure `domain::merkle` module in a new crate, `kyrbeis-ledger`, and add a `merkle` section to `skeleton/vectors/vectors.json`. The plan follows the design as written, including choices X1 to X6. Work is strict TDD: every implementation task is preceded by a task that writes the failing test and runs it to see it fail. A compile error does not count as a failing test. Every task is required, including the property tests.

Order of work: crate scaffold, then vectors (generator first, because it is the independent source of expected values), then API stubs with the first failing tests, then `error.rs`, tree root and split, frontier, proof generation, the verifier, the remaining properties, and the final checks.

Rules that hold for every task:

- Do not touch `skeleton/crates/kyrbeis-hash` (source or tests), the existing values in `vectors.json`, `requirements.md`, `design.md` (except the user-approved edits listed in task 12.7), or anything under `.kiro/steering`.
- Do not commit to git, stage files, or start work outside the merkle-proofs scope. The changes stay in the working tree for the user to review.
- The expected prefixes in MRK-7.7 to MRK-7.12 are fixed. If the generator or the Rust code disagrees with a prefix, the generator or the code is wrong. Never edit a prefix to match the output (MRK-7.14).
- Placeholder bodies in stubs are deliberate wrong answers (for example an empty root, an empty path, or `false`). They never use `unwrap`, `expect`, `todo!`, `unimplemented!` or `panic!`, so that the final grep proves no placeholder is left.
- No file in the crate, and neither `generate.mjs` nor `merkle.mjs`, may pass 300 lines. If a file nears 280 lines, stop and ask the user. MRK-6.6 fixes the file list, so splitting a file needs a requirements change and is not something to do alone.
- Test helpers are repeated in each of the six test files (decision X6). There is no `tests/common/mod.rs`.

## Tasks

- [x] 1. Scaffold the `kyrbeis-ledger` crate
  - [x] 1.1 Create the crate manifest and empty module files
    - Read `skeleton/crates/kyrbeis-hash/Cargo.toml` and copy its exact `hex` and `proptest` version requirements. Do not edit that file.
    - Create `skeleton/crates/kyrbeis-ledger/Cargo.toml` as in the design: package `kyrbeis-ledger`, `version = "0.1.0"`, `edition.workspace = true`, production dependency `kyrbeis-hash` by path only, development dependencies `hex`, `proptest` and `serde_json` only.
    - Create `src/lib.rs` with `pub mod domain;`, `src/domain/mod.rs` with `pub mod merkle;`, and `src/domain/merkle/mod.rs` with the four declarations `mod error; mod frontier; mod tree; mod verify;`. These three files hold declarations and comments only.
    - Create `src/domain/merkle/error.rs`, `frontier.rs`, `tree.rs` and `verify.rs` as empty files holding a one-line comment each.
    - Do not edit the root `Cargo.toml`. The member glob `skeleton/crates/*` already matches the new directory.
    - _Requirements: MRK-6.5, MRK-6.6, MRK-6.7_

  - [x] 1.2 Confirm the workspace builds
    - Run `cargo build --workspace` and `cargo test -p kyrbeis-hash`. Both must succeed, and the hashing kernel test results must match what they were before this task.
    - Run `git status --short` and confirm that the only changes are the new `skeleton/crates/kyrbeis-ledger/` directory, a new `kyrbeis-ledger` entry in `Cargo.lock`, and the spec folder. If anything under `kyrbeis-hash` or the root `Cargo.toml` changed, undo that change.
    - _Requirements: MRK-6.5, MRK-6.6, MRK-6.13_

- [x] 2. Write the Merkle vectors with independent Node code
  - [x] 2.1 Write the prefix guard first and watch the generator fail
    - Create `skeleton/vectors/merkle.mjs`. It imports only `crypto`. It exports `merkleVectors()` and holds the table of expected prefixes copied from the requirements, not from any output:
      - Leaf 0 starts with `305df59f`.
      - Root at size 2 starts with `60a53eed`, at size 4 `bdd1c5ff`, at size 7 `0b007fb9`.
      - Inclusion path, index 3 at size 7: `fca89f57`, `60a53eed`, `8eae6bd3`.
      - Inclusion path, index 6 at size 7: `985bb5d3`, `bdd1c5ff`.
      - Consistency path, 4 to 7: `8eae6bd3`.
      - Consistency path, 3 to 7: `fca89f57`, `f7683632`, `60a53eed`, `8eae6bd3`.
    - Add a check function that compares the first 8 hex characters of each value with the table and throws an error naming the first differing value, for example `leaf 0` or `inclusion 3 at 7, hash 2`. For now `merkleVectors()` returns empty arrays for `leaves`, `roots`, `inclusion_proofs` and `consistency_proofs`, then runs the check before returning.
    - Edit `skeleton/vectors/generate.mjs` minimally: add `import { merkleVectors } from './merkle.mjs';` and build `const output = { merkle: merkleVectors(), ...vectors };` so `merkle` is the first key (decision D3). Serialise with the same `JSON.stringify(output, null, 2)` call and no trailing newline. Leave the existing `writeFileSync` call for now.
    - Before running, copy `vectors.json` to a temporary file outside the repository. Run `node skeleton/vectors/generate.mjs`. It must exit non-zero with a message naming a differing value, and `cmp` must show `vectors.json` unchanged. Show the output.
    - _Requirements: MRK-7.1, MRK-7.7, MRK-7.8, MRK-7.9, MRK-7.10, MRK-7.11, MRK-7.12, MRK-7.13, MRK-7.14_

  - [x] 2.2 Implement the Merkle vector code and run the generator
    - In `merkle.mjs`, write the independent code from the design: `sha256` over `Buffer.concat`, `leafHash` (prefix byte `0x00`), `nodeHash` (prefix byte `0x01`), `EMPTY` as SHA-256 of the empty string, `splitPoint` by doubling (not the highest-bit form the Rust code uses), `mth`, `path` (PATH) and `subproof` (SUBPROOF). Use only the built-in `crypto` module. Do not call Rust, Cargo or any Rust-built binary.
    - Build the Test_Leaves from the strings `leaf-0` to `leaf-6` (plain ASCII bytes, hashed over their UTF-8 bytes), the seven roots for sizes 1 to 7, exactly two inclusion proofs (index 3 and index 6, both at size 7) and exactly two consistency proofs (4 to 7 and 3 to 7). Shape and key names are those in the design's "Vector shape" section: `leaf_index`, `tree_size`, `path`, `root` for inclusion, and `old_size`, `new_size`, `path`, `old_root`, `new_root` for consistency. Every hash is 64 lowercase hex characters from `buf.toString('hex')`.
    - Keep the prefix check from 2.1 in place and run it on the real values before returning.
    - Run `node skeleton/vectors/generate.mjs`. It must now exit 0. If it exits non-zero with a prefix mismatch, the generator code is wrong. Fix the code and never the table.
    - Run `git diff --numstat skeleton/vectors/vectors.json`. The removed column must be `0`. Run `git diff skeleton/vectors/vectors.json` and confirm that every changed line starts with `+` (apart from the diff headers) and that the existing sections are untouched.
    - _Requirements: MRK-7.1, MRK-7.2, MRK-7.3, MRK-7.4, MRK-7.5, MRK-7.6, MRK-7.15_

  - [x] 2.3 Show that a failed write is not yet handled
    - With the current `writeFileSync` still in place, copy `vectors.json` to a temporary file, run `chmod a-w skeleton/vectors`, and run the generator. The requirement is a non-zero exit, a printed write error and unchanged content. Record what happens: the old code writes straight into the file and exits 0, which shows the test failing.
    - Run `chmod u+w skeleton/vectors` to restore the directory, then `cmp` the file against the temporary copy. The generator output is deterministic, so the content is identical.
    - _Requirements: MRK-7.17_

  - [x] 2.4 Write `vectors.json` through a temporary file and a rename
    - In `generate.mjs`, replace the single `writeFileSync` call by the `writeAtomically` function from the design (decision X4): write `vectors.json.tmp`, then `renameSync` it over the target. On any error, remove the temporary file, print `error: could not write <file>: <message>` to stderr and exit with status 1. All values are computed in memory before any file is touched.
    - If `generate.mjs` would pass 300 lines, move the function into `merkle.mjs` or a small helper next to it, and keep the `import` list minimal.
    - Repeat the check from 2.3: `chmod a-w skeleton/vectors`, run the generator, and confirm a non-zero exit, the printed `could not write` line, no leftover `.tmp` file and an unchanged `vectors.json` (`cmp` against the temporary copy). Restore the permissions with `chmod u+w skeleton/vectors` even if a step fails.
    - _Requirements: MRK-7.17_

  - [x] 2.5 Check the generator output against the fixed prefixes independently
    - Write a one-off `node -e` check (not a repository file) that reads `vectors.json` and compares it with the prefixes typed out by hand from this task list, without importing anything from `merkle.mjs`. It must confirm:
      - `Object.keys(...)[0]` is `merkle`.
      - `leaves` has 7 entries with inputs `leaf-0` to `leaf-6` in order, and leaf 0 starts with `305df59f`.
      - `roots` has 7 entries for sizes 1 to 7, and the roots at 2, 4 and 7 start with `60a53eed`, `bdd1c5ff` and `0b007fb9`.
      - `inclusion_proofs` has exactly 2 entries, (3, 7) with path prefixes `fca89f57`, `60a53eed`, `8eae6bd3` and (6, 7) with `985bb5d3`, `bdd1c5ff`.
      - `consistency_proofs` has exactly 2 entries, (4, 7) with path prefix `8eae6bd3` and (3, 7) with `fca89f57`, `f7683632`, `60a53eed`, `8eae6bd3`.
      - Every hash is 64 lowercase hex characters, and each proof has exactly the keys named in MRK-7.6.
    - A mismatch means the generator is wrong. State that in the report and fix the generator. Never edit an expected prefix.
    - _Requirements: MRK-7.2, MRK-7.3, MRK-7.4, MRK-7.5, MRK-7.6, MRK-7.7, MRK-7.8, MRK-7.9, MRK-7.10, MRK-7.11, MRK-7.12, MRK-7.14_

  - [x] 2.6 Confirm idempotence and that the kernel still reads the file
    - Run the generator, copy `vectors.json` to a temporary file, run it again, and `cmp` the two. They must be byte-identical. Confirm `git diff --numstat` still shows `0` removed lines, and that the file still ends without a trailing newline (`tail -c 1` is `}`).
    - Run `wc -l` on `generate.mjs` and `merkle.mjs`. Both must be at most 300.
    - Run `cargo test -p kyrbeis-hash`. Every kernel vector test must still pass against the regenerated file.
    - _Requirements: MRK-7.15, MRK-7.16, MRK-6.9, MRK-6.13_

- [x] 3. Checkpoint - Vectors done
  - Run `node skeleton/vectors/generate.mjs`, then `git diff --numstat skeleton/vectors/vectors.json`, then `cargo test --workspace`. Show the output of all three.
  - Record the pass count of every `kyrbeis-hash` test binary. These are the baseline for task 12.3.
  - Ensure all tests pass, ask the user if questions arise.

- [x] 4. Add the public API stubs and the failing vector tests
  - [x] 4.1 Add stubs with final signatures and wrong-answer bodies
    - In `verify.rs`: `pub type Hash = [u8; 32];`, the structs `InclusionProof` and `ConsistencyProof` with the derives and `pub` fields from the design (decision X1), and `verify_inclusion` and `verify_consistency` returning `false`.
    - In `error.rs`: the `MerkleError` enum with the four variants and the derives `Debug, Clone, Copy, PartialEq, Eq`. Write `Display` by hand returning an empty string, and an empty `impl std::error::Error`. No derive macro and no error crate.
    - In `frontier.rs`: the `Frontier` struct (private `size` and `edge`) and the methods `empty`, `push` (returns `Result<(), MerkleError>`, decision X2), `size`, `edge`, `root`, `from_parts` and `pub(super) from_leaves`, each returning a wrong answer.
    - In `tree.rs`: the `MerkleTree` struct (private `leaves: Vec<Hash>`, derives `Debug, Default, PartialEq, Eq`) and the methods `new`, `from_leaves`, `push`, `size`, `root_at`, `inclusion_proof`, `consistency_proof` and `frontier`, each returning a wrong answer.
    - In `src/domain/merkle/mod.rs` and `src/lib.rs`, add the `pub use` lines so the crate root exports exactly `Hash`, `MerkleTree`, `Frontier`, `InclusionProof`, `ConsistencyProof`, `MerkleError`, `verify_inclusion` and `verify_consistency`. Both files stay free of functions, types, constants and tests.
    - Run `cargo build --workspace`. It must succeed.
    - _Requirements: MRK-6.1, MRK-6.3, MRK-6.7, MRK-6.8, MRK-3.8_

  - [x] 4.2 Write `tests/merkle_vectors.rs` and see it fail
    - Use `include_str!("../../../vectors/vectors.json")`. Read the `merkle` section with `serde_json` (decision X5): parse the text with `serde_json::from_str::<serde_json::Value>` and take `["merkle"]`. Turn each hex string into bytes with `hex::decode`.
    - `serde_json` is a development dependency of `kyrbeis-ledger` (MRK-6.5 as updated, by the user's decision). If the file still goes over the 300-line limit, stop and ask the user.
    - Write the tests:
      - Rebuild each of the seven Test_Leaves from its input string with `kyrbeis_hash::leaf_hash` and compare all 64 hex characters with the vector hash.
      - Compare every root for sizes 1 to 7 with `MerkleTree::root_at`.
      - Compare the path of each of the two inclusion proofs and the two consistency proofs, hash by hash, with the proofs generated by `MerkleTree`.
      - Check the 8-character prefixes of MRK-7.7 to MRK-7.12, typed into the test from the requirements, not read from the file.
      - Check that each vector inclusion proof verifies against its stored `root`, and each vector consistency proof against its stored `old_root` and `new_root`.
      - Every assertion message names the Test_Leaf index, the tree size, or the proof sizes and indices.
    - Run `cargo test -p kyrbeis-ledger --test merkle_vectors`. The tests must fail on assertions (the stubs give wrong answers), and the run must compile. Show the failing output.
    - _Requirements: MRK-7.2, MRK-7.3, MRK-7.4, MRK-7.5, MRK-7.7, MRK-7.8, MRK-7.9, MRK-7.10, MRK-7.11, MRK-7.12, MRK-7.13, MRK-7.14, MRK-7.18, MRK-7.19, MRK-7.20, MRK-7.21, MRK-6.12_

- [x] 5. Implement `error.rs`
  - [x] 5.1 Write the failing error-type tests
    - Create `tests/merkle_rules.rs`. Add tests that `Display` gives a non-empty text for each of the four variants, that no two variants give the same text (compare every pair), and that a `MerkleError` converts to `Box<dyn std::error::Error>`.
    - Run `cargo test -p kyrbeis-ledger --test merkle_rules`. The `Display` tests must fail because the stub returns an empty string. Show the output.
    - _Requirements: MRK-3.8, MRK-3.11, MRK-6.12_

  - [x] 5.2 Implement `MerkleError`
    - Write `Display` by hand as one `match` with the four texts from the design's error table, and keep the empty `impl std::error::Error`. No derive macro and no error-handling crate.
    - Run `cargo test -p kyrbeis-ledger --test merkle_rules`. The error-type tests must pass.
    - _Requirements: MRK-3.8, MRK-3.11_

- [x] 6. Implement the tree root and the split
  - [x] 6.1 Write the failing root tests
    - In `tests/merkle_rules.rs`, add: one test that the root of zero leaves equals `empty_root()`, one test that the root of a single leaf equals that leaf byte for byte, `root_at(0)` equals `empty_root()`, `root_at(n)` succeeds at the leaf count, `root_at(n + 1)` returns `SizeOutOfRange` and leaves the tree equal to an identical tree built the same way, and `size()` equals the leaf count as a `u64`.
    - Create `tests/merkle_properties.rs`. Add the shared `ProptestConfig` (256 cases, `FileFailurePersistence::Direct("tests/regressions/merkle_properties.txt")`), the generators from the design (`leaves()`, `size()`) and Property 1, written against an independent model: the RFC 9162 section 2.1.2 stack algorithm, written in the test file.
    - Put `// proves MRK-1` on the line directly above the property test.
    - Run `cargo test -p kyrbeis-ledger --test merkle_rules --test merkle_properties`. The new tests must fail on assertions. Show the output.
    - **Property 1: Root agrees with an independent model, however the tree is built**
    - **Validates: Requirements MRK-1.3, MRK-1.4, MRK-1.6, MRK-1.7**
    - _Requirements: MRK-1.1, MRK-1.2, MRK-1.3, MRK-1.4, MRK-1.5, MRK-1.6, MRK-1.7, MRK-1.9, MRK-6.10, MRK-6.11, MRK-6.12_

  - [x] 6.2 Implement `MerkleTree` construction, `split_point`, `split`, `subtree_root` and `root_at`
    - In `tree.rs`, implement `new`, `from_leaves`, `push`, `size` (`u64::try_from(len).unwrap_or(u64::MAX)`), the private `prefix` (the only place a `u64` size becomes an index, using `try_from` and `Vec::get(..n)`), `split_point` (highest set bit of `n - 1`, using `checked_sub`, `checked_ilog2` and `checked_shl`), `split` (using `split_at_checked`), `subtree_root` and `root_at`.
    - Hash only through `leaf_hash`, `node_hash` and `empty_root` from `kyrbeis-hash`. Read leaves through slices. Use no `clone`, `to_vec` or `collect` on leaves, no `as` cast, no `unwrap` or `expect`.
    - Run `cargo test -p kyrbeis-ledger --test merkle_rules --test merkle_properties`. The root tests and Property 1 must pass. In `merkle_vectors`, the root and leaf-hash tests must now pass; the proof tests still fail.
    - _Requirements: MRK-1.1, MRK-1.2, MRK-1.3, MRK-1.4, MRK-1.5, MRK-1.6, MRK-1.7, MRK-6.1, MRK-6.2, MRK-6.3_

- [x] 7. Implement the frontier
  - [x] 7.1 Write the failing frontier tests
    - In `tests/merkle_rules.rs`, add tests for: `Frontier::empty()` (size 0, empty edge, root `empty_root()`); `from_parts` returning `InvalidFrontier` for one hash too few (using a size above zero) and one hash too many; `from_parts(0, vec![])` succeeding; a size-1 frontier returning its single edge hash unchanged as the root; and `push` on `Frontier::from_parts(u64::MAX, ...)` (with 64 hashes) returning `SizeOutOfRange` and leaving the frontier equal to a copy taken before the call (decision X2).
    - In `tests/merkle_properties.rs`, add Property 9 (the frontier root equals the tree root at every size from 1 to 300, built by `push`, rebuilt by `from_parts`, and equal to `MerkleTree::frontier()`, with the tree unchanged) and Property 10 (`from_parts` accepts exactly `size.count_ones()` hashes, for sizes up to `u64::MAX` and lists of 0 to 70 hashes). Put `// proves MRK-5` directly above each.
    - Run the two test files. The new tests must fail on assertions. Show the output.
    - **Property 9: The frontier root equals the tree root at every size**
    - **Validates: Requirements MRK-5.1, MRK-5.3, MRK-5.4, MRK-5.7, MRK-5.8, MRK-5.11**
    - **Property 10: `from_parts` accepts exactly the right number of hashes**
    - **Validates: Requirements MRK-5.5, MRK-5.6**
    - _Requirements: MRK-5.2, MRK-5.9, MRK-5.12, MRK-6.10, MRK-6.11, MRK-6.12_

  - [x] 7.2 Implement `Frontier` and `MerkleTree::frontier`
    - In `frontier.rs`, implement `empty`, `size`, `edge`, `root` (fold from the smallest subtree upward with `node_hash`; one hash is returned unchanged; empty gives `empty_root()`), the private `merge_in` (one merge per trailing 1 bit, no indexing), `push` (`checked_add` first, so a failed push changes nothing), `from_parts` (compare `hashes.len()` with `size.count_ones()`) and `pub(super) from_leaves` (runs `merge_in` over a slice with a running counter and cannot fail).
    - Do not add `inclusion_proof` or `consistency_proof` to `Frontier`.
    - In `tree.rs`, implement `MerkleTree::frontier` as a call to `Frontier::from_leaves(&self.leaves)`, with `&self` only.
    - Run the two test files. The frontier tests and Properties 9 and 10 must pass.
    - _Requirements: MRK-5.1, MRK-5.2, MRK-5.3, MRK-5.4, MRK-5.5, MRK-5.6, MRK-5.7, MRK-5.10, MRK-5.11, MRK-5.12, MRK-6.1, MRK-6.3_

- [x] 8. Implement proof generation
  - [x] 8.1 Write the failing proof-generation tests
    - Create `tests/merkle_proof_rules.rs` (the fourth test file, added by the user's decision because `merkle_rules.rs` would pass 300 lines) and in it add the boundary tests of MRK-3.9 on a tree of n leaves, each with an input that triggers only that error: `inclusion_proof` with `leaf_index == tree_size`; `inclusion_proof` with `tree_size == n + 1` and `leaf_index < tree_size`; `consistency_proof(0, new_size)` with `new_size <= n`; `consistency_proof` with `old_size == new_size + 1`; `consistency_proof` with `new_size == n + 1` and `old_size <= new_size`; `root_at(n + 1)`. Add the two precedence examples: `inclusion_proof(5, 3)` on 2 leaves gives `IndexOutOfRange`, and `consistency_proof(0, 9)` on 2 leaves gives `InvalidRange`. Also test `inclusion_proof(0, 0)` (`IndexOutOfRange`).
    - Add the exhaustive grid for Property 8: leaf counts 0 to 40, arguments 0 to 45, for `inclusion_proof`, `consistency_proof` and `root_at`, compared with an oracle written from the rules of MRK-3 in the test file. Check that the `IndexOutOfRange` and `InvalidRange` outcomes are the same for every leaf count, that errors return no value, and that the tree is unchanged. Put `// proves MRK-3` directly above the grid test.
    - Add tests that `consistency_proof(m, m)` has an empty path (MRK-2.11), that an `inclusion_proof` returns the given `leaf_index` and `tree_size`, and that the path length is at most `ceil(log2(tree_size))` for every tree size from 1 to 64 and every index (empty for size 1), computed with integer arithmetic in the test.
    - Run `cargo test -p kyrbeis-ledger`. The new tests must fail on assertions; the proof-path tests in `merkle_vectors` still fail. Show the output.
    - **Property 8: Argument errors do not depend on the number of leaves**
    - **Validates: Requirements MRK-1.5, MRK-3.1, MRK-3.2, MRK-3.3, MRK-3.4, MRK-3.5, MRK-3.6, MRK-3.7, MRK-3.10**
    - _Requirements: MRK-2.1, MRK-2.2, MRK-2.10, MRK-2.11, MRK-3.1, MRK-3.2, MRK-3.3, MRK-3.4, MRK-3.5, MRK-3.6, MRK-3.7, MRK-3.9, MRK-3.10, MRK-6.12_

  - [x] 8.2 Implement `inclusion_proof`, `consistency_proof`, `build_path` and `build_subproof`
    - In `tree.rs`, implement `build_path` (RFC 6962 PATH) and `build_subproof` (RFC 6962 SUBPROOF) over slices, and the two public methods with the check order of decision D1: argument-only checks first (`IndexOutOfRange`, `InvalidRange`), then `prefix` for `SizeOutOfRange`. Convert `leaf_index` and `old_size` with `try_from` and `map_err` after the range checks.
    - Run `wc -l` on `tree.rs`. If it is above 280 lines, stop and ask the user. Do not shrink the code to fit and do not add a file.
    - Run `cargo test -p kyrbeis-ledger`. The proof-generation tests and the Property 8 grid must pass, and the path comparisons in `merkle_vectors` must pass. Only the tests that call the verifiers may still fail.
    - _Requirements: MRK-2.1, MRK-2.2, MRK-2.10, MRK-2.11, MRK-3.1, MRK-3.2, MRK-3.3, MRK-3.4, MRK-3.5, MRK-3.7, MRK-6.1, MRK-6.2, MRK-6.3, MRK-6.9_

- [x] 9. Implement the verifiers
  - [x] 9.1 Write the failing verifier tests
    - In `tests/merkle_proof_rules.rs`, add: `verify_consistency` true for equal roots and false for unequal roots with equal sizes (at least 1) and an empty path; false for a non-empty path with equal sizes; false for `old_size > new_size`; false for `old_size == 0`. Add the MRK-4.12 sweep for tree sizes 1 to 64 and every `leaf_index`: `verify_inclusion` is false for a wrong leaf hash, for `leaf_index == tree_size`, for a path with one extra hash, and for a wrong root; for every non-empty path it is also false for the last hash removed and for one bit flipped in a single path hash at every path position. Also test `tree_size == 0` and a path longer than 65 hashes.
    - In `tests/merkle_properties.rs`, add Property 3 (generated inclusion proofs verify, carry the given index and size, and stay within `ceil(log2(tree_size))`) and Property 5 (generated consistency proofs verify for every pair of sizes with `1 <= old_size <= new_size <= 300`, and the path is empty exactly when the sizes are equal). Put `// proves MRK-2` directly above each.
    - Run `cargo test -p kyrbeis-ledger`. The new tests must fail because the stub verifiers return `false`. Show the output.
    - **Property 3: Generated inclusion proofs verify and stay short**
    - **Validates: Requirements MRK-2.1, MRK-2.6, MRK-2.10**
    - **Property 5: Generated consistency proofs verify**
    - **Validates: Requirements MRK-2.2, MRK-2.8, MRK-2.11**
    - _Requirements: MRK-2.3, MRK-2.4, MRK-2.12, MRK-4.2, MRK-4.3, MRK-4.4, MRK-4.5, MRK-4.6, MRK-4.9, MRK-4.10, MRK-4.11, MRK-4.12, MRK-4.13, MRK-6.10, MRK-6.11, MRK-6.12_

  - [x] 9.2 Implement `verify_inclusion` and `verify_consistency`
    - In `verify.rs`, add `MAX_PATH_LEN = 65` and write the two iterative RFC 9162 algorithms exactly as in the design, with `f` and `s` for the RFC's `fn` and `sn`. Combine hashes only through `node_hash`. Take no tree or leaf list. Allocate nothing. Never index. Shift only by 1. The only subtractions are `tree_size - 1`, `old - 1` and `new - 1`, after the guards that make them safe.
    - Handle the equal-size consistency case on its own: true only for an empty path and equal roots.
    - Run `cargo test -p kyrbeis-ledger`. Every test written so far, including all of `merkle_vectors`, Properties 1, 3, 5, 8, 9 and 10, and the rules tests, must pass.
    - _Requirements: MRK-2.3, MRK-2.4, MRK-2.5, MRK-4.1, MRK-4.2, MRK-4.3, MRK-4.4, MRK-4.5, MRK-4.6, MRK-4.7, MRK-4.8, MRK-4.9, MRK-4.10, MRK-6.1, MRK-6.3, MRK-6.4_

- [x] 10. Checkpoint - Verifier done
  - Run `cargo test --workspace` and show the full output, including every test binary of `kyrbeis-hash` and `kyrbeis-ledger`.
  - Ensure all tests pass, ask the user if questions arise.

- [x] 11. Soundness properties and test hardening
  - [x] 11.1 Measure the cost of the MRK-1.8 bit-flip property before settling its shape
    - Write a draft of Property 2 in `tests/merkle_properties.rs` in its literal form: for a list of 1 to 300 leaves, every leaf index and every one of the 256 bits of that leaf hash, flip the bit and show the root changes (recompute along the inclusion path with `verify_inclusion` against the original root, and recompute a few sampled pairs in full with `from_leaves` and `root_at`). Use `cases: 256`.
    - Run only that test in a debug build: `cargo test -p kyrbeis-ledger --test merkle_properties <test name> -- --nocapture`, wrapped in `time`. Record the measured wall-clock time and the number of cases. Also run the whole properties file and record its total time.
    - If the single test takes longer than about 60 seconds in the debug run, or the file is otherwise too slow to run on every commit, stop here and ask the user. Show the measured numbers and the two options named in the design (a requirements change that samples leaf positions, or the `[profile.dev.package.sha2] opt-level = 3` override in the root `Cargo.toml`). Do not edit the requirement, reduce the cases, sample leaf positions, or add the profile override without the user's answer.
    - If the time is acceptable, continue to 11.2 with the literal shape and record the numbers in the report.
    - _Requirements: MRK-1.8, MRK-6.10_

  - [x] 11.2 Finish the bit-flip property
    - Keep the shape settled in 11.1. Put `// proves MRK-1` directly above the test, and keep `cases: 256`.
    - Run `cargo test -p kyrbeis-ledger --test merkle_properties`. The property must pass against the real code. Its failing run is shown in 11.6 by a deliberate break.
    - **Property 2: Flipping one bit of a leaf hash changes the root**
    - **Validates: Requirements MRK-1.8**
    - _Requirements: MRK-1.8, MRK-6.10, MRK-6.11_

  - [x] 11.3 Write the wrong-leaf property
    - Add Property 4 in the new fifth test file `tests/merkle_more_properties.rs`, created in this task (the user's decision, X6, because `merkle_properties.rs` would pass 300 lines). The file has its own shared `config()` persisting failures to `tests/regressions/merkle_more_properties.txt` (`FileFailurePersistence::Direct`), and local copies of the generators and helpers it needs; helpers are repeated per file (X6).
    - Property 4: for tree sizes 2 to 300, an index `i` and another index `j` with a different leaf hash, `verify_inclusion` is false for the leaf hash at `j` with the proof for `i` and `root_at(tree_size)`. Put `// proves MRK-2` directly above it.
    - Run `cargo test -p kyrbeis-ledger --test merkle_more_properties` and confirm it passes against the real code.
    - **Property 4: An inclusion proof does not verify another leaf**
    - **Validates: Requirements MRK-2.7, MRK-4.7**
    - _Requirements: MRK-2.7, MRK-2.12, MRK-4.7, MRK-6.10, MRK-6.11_

  - [x] 11.4 Write the changed-old-journal property
    - Add Property 6 to `tests/merkle_more_properties.rs` (created in 11.3, persisting failures to `tests/regressions/merkle_more_properties.txt`): for `new_size` 1 to 300, `old_size` 1 to `new_size` and every leaf index inside `old_size`, flipping one bit of that leaf hash in the old prefix gives an old root for which `verify_consistency` with the original proof and original new root is false. Build the old root of the changed prefix with `MerkleTree::from_leaves` on a copy of that prefix, the one place a copy is allowed. Put `// proves MRK-2` directly above it.
    - Run `cargo test -p kyrbeis-ledger --test merkle_more_properties` and confirm it passes against the real code.
    - **Property 6: A consistency proof does not verify a changed old journal**
    - **Validates: Requirements MRK-2.9, MRK-4.8**
    - _Requirements: MRK-2.9, MRK-2.12, MRK-4.8, MRK-6.10, MRK-6.11_

  - [x] 11.5 Write the never-panics property
    - Add Property 7 to `tests/merkle_more_properties.rs` (created in 11.3, persisting failures to `tests/regressions/merkle_more_properties.txt`) with the `wide_size()` generator from the design (a local copy, X6): arbitrary `tree_size`, `leaf_index`, `old_size` and `new_size` from 0 to `u64::MAX` (edges over-represented), paths of 0 to 1,000 arbitrary hashes, arbitrary 32-byte hashes. Both verifiers must return a `bool` without panicking. Assert false when the sizes or path length rule a valid proof out (tree size 0, index at or above size, old size 0, old size above new size, more than 65 hashes), and false for unrelated arbitrary hashes, excluding the draw of equal sizes with an empty path and equal roots. Put `// proves MRK-4` directly above it.
    - Run `cargo test -p kyrbeis-ledger --test merkle_more_properties` and confirm it passes against the real code.
    - **Property 7: The verifiers return false, never panic, on arbitrary input**
    - **Validates: Requirements MRK-4.1, MRK-4.2, MRK-4.3, MRK-4.4, MRK-4.5, MRK-4.6, MRK-4.14**
    - _Requirements: MRK-4.1, MRK-4.14, MRK-6.10, MRK-6.11_

  - [x] 11.6 Show that the soundness properties can fail
    - Properties 2, 4, 6 and 7 pass on first run against the real code, so each must be shown able to fail. Before any edit, copy `verify.rs` and `tests/regressions/` (if it exists) to a temporary directory outside the repository.
    - Apply one temporary break at a time to `verify.rs`, run the matching test (Property 2 in `--test merkle_properties`; Properties 4, 6 and 7 in `--test merkle_more_properties`), and confirm it fails: `verify_inclusion` ignoring the leaf hash (Properties 2 and 4); `verify_consistency` skipping the old-root comparison (Property 6); `verify_inclusion` returning `true` when the path is empty and the sizes are wild, or an unguarded subtraction (Property 7). Show each failing output.
    - After each break, restore `verify.rs` from the copy and `cmp` it against the copy. The crate is not committed, so `git diff` cannot show the restore.
    - Note which run first created `tests/regressions/merkle_properties.txt` and which created `tests/regressions/merkle_more_properties.txt`. That shows a failing property writes its seed to its file (MRK-6.14). Those seeds come from a deliberate break and not from a real counterexample, so after the checks restore `tests/regressions/` to its state before this task (delete the file if it did not exist). Say so in the report.
    - Run `cargo test -p kyrbeis-ledger` once more on the restored code. All tests must pass.
    - _Requirements: MRK-6.12, MRK-6.14, MRK-1.8, MRK-2.7, MRK-2.9, MRK-4.1_

  - [x] 11.7 Check the property suite as a whole
    - Count the `proptest!` blocks and the `// proves MRK-` lines in each of `tests/merkle_properties.rs` (Properties 1, 2, 3, 5, 9, 10) and `tests/merkle_more_properties.rs` (Properties 4, 6, 7), and confirm each property has its tag on the line directly above it. The Property 8 grid in `merkle_proof_rules.rs` has its own `// proves MRK-3` line. The four sweeps in `tests/merkle_sweeps.rs` (Properties 3 and 5 up to size 300, Properties 4 and 6 up to size 64) are plain tests, each with its own `// proves MRK-2` line.
    - Confirm every `proptest!` block uses `cases: 256` or more, and that every tree size drawn in a tree-size property lies in 1 to 300 (size 0 only in Property 1 and the Property 8 grid).
    - Run `wc -l` on every file in `tests/`. Each must be at most 300. If `merkle_properties.rs`, `merkle_more_properties.rs`, `merkle_rules.rs` or `merkle_proof_rules.rs` is above 280, stop and ask the user. Do not add a file.
    - If any property failed in any run, keep the seed under `tests/regressions/`, report it, and stop for the user to open a bugfix spec. Do not fix or hide a real counterexample.
    - _Requirements: MRK-6.9, MRK-6.10, MRK-6.11, MRK-6.14_

- [x] 12. Final checks
  - [x] 12.1 Format check
    - Run `cargo fmt --check`. It must exit 0. If it reports differences, run `cargo fmt -p kyrbeis-ledger` and check again. Do not format `kyrbeis-hash`.
    - _Requirements: MRK-6.13_

  - [x] 12.2 Clippy
    - Run `cargo clippy --workspace --all-targets -- -D warnings`. It must exit 0 with zero warnings. Fix warnings in the new crate only.
    - _Requirements: MRK-6.13_

  - [x] 12.3 Full test run with per-binary counts
    - Run `cargo test --workspace` and report the pass, fail and ignored counts for each test binary, separately for `kyrbeis-hash` (unit tests, each integration test file, doc tests) and `kyrbeis-ledger` (`merkle_vectors`, `merkle_rules`, `merkle_proof_rules`, `merkle_properties`, `merkle_more_properties`, `merkle_sweeps`, doc tests).
    - Compare the `kyrbeis-hash` counts with the baseline from task 3. They must be identical, with zero failures.
    - _Requirements: MRK-6.13, MRK-7.18_

  - [x] 12.4 Generator twice
    - Run `node skeleton/vectors/generate.mjs`, copy `vectors.json` aside, run it again, and `cmp` the two files. They must be byte-identical. Run `git diff --numstat skeleton/vectors/vectors.json` before and after the second run. The output must be the same, with `0` removed lines.
    - _Requirements: MRK-7.15, MRK-7.16_

  - [x] 12.5 Forbidden patterns in `src`
    - From the repository root, run the greps from the design. Each must print nothing:
      - `grep -rnE 'unwrap\(|expect\(|unsafe|\bf32\b|\bf64\b|\.clone\(\)|to_vec|\.collect|\bas +(u|i)(8|16|32|64|128|size)\b|todo!|unimplemented!|panic!' skeleton/crates/kyrbeis-ledger/src`
      - `grep -rnE 'sha2|Sha256|Hasher|async|await|static mut|Mutex|OnceLock|Atomic|std::(fs|net|env|time|io|process)|rand' skeleton/crates/kyrbeis-ledger/src`
      - `grep -nE '\b(fn|struct|enum|const|static|impl|type)\b|#\[test\]' skeleton/crates/kyrbeis-ledger/src/lib.rs skeleton/crates/kyrbeis-ledger/src/domain/merkle/mod.rs`
    - Also confirm `frontier.rs` has no `inclusion_proof` or `consistency_proof`, and run `cargo tree -p kyrbeis-ledger -e normal --depth 1` (only `kyrbeis-hash`) and `cargo tree -p kyrbeis-ledger -e dev --depth 1` (only `hex`, `proptest` and `serde_json`).
    - A hit in a comment counts. Reword the comment. `unwrap_or` and `unwrap_or_else` do not match.
    - _Requirements: MRK-5.10, MRK-6.1, MRK-6.2, MRK-6.3, MRK-6.4, MRK-6.5, MRK-6.7_

  - [x] 12.6 File sizes, file list and regression files
    - Run `find skeleton/crates/kyrbeis-ledger -type f -exec wc -l {} +` and confirm that no file is above 300 lines. Check `generate.mjs` and `merkle.mjs` too.
    - Run `find skeleton/crates/kyrbeis-ledger -type f | sort` and compare with the allowed list: `Cargo.toml`, `src/lib.rs`, `src/domain/mod.rs`, `src/domain/merkle/mod.rs`, `tree.rs`, `frontier.rs`, `verify.rs`, `error.rs`, `tests/merkle_vectors.rs`, `tests/merkle_rules.rs`, `tests/merkle_proof_rules.rs`, `tests/merkle_properties.rs`, `tests/merkle_more_properties.rs`, `tests/merkle_sweeps.rs`, and files under `tests/regressions/` (`merkle_properties.txt` and `merkle_more_properties.txt`). Anything else is removed.
    - Run `git check-ignore -v` on `skeleton/crates/kyrbeis-ledger/tests/regressions/merkle_properties.txt` and on `.../merkle_more_properties.txt`. Each must print nothing and exit 1, which means the path is not ignored. The files may not exist if no property has failed, and that is fine. Never create a fake seed.
    - _Requirements: MRK-6.6, MRK-6.9, MRK-6.14_

  - [x] 12.7 Scope check
    - Run `git status --short` and `git diff --stat`. Confirm that nothing changed under `skeleton/crates/kyrbeis-hash` or `.kiro/steering`, and that `vectors.json` shows added lines only. `requirements.md`, `design.md` and the root `Cargo.toml` were changed ONLY by user-approved edits: requirements MRK-6.5 (`serde_json`) and MRK-6.6 (fourth and fifth test files), design X5/X6 and related text, and the root `Cargo.toml` `[profile.dev.package.sha2] opt-level = 3` override. Confirm nothing else changed in them. Confirm that the new files are `skeleton/crates/kyrbeis-ledger/`, `skeleton/vectors/merkle.mjs`, the `Cargo.lock` entry, the edit to `generate.mjs`, and this spec folder.
    - Confirm nothing was staged or committed.
    - _Requirements: MRK-6.5, MRK-6.6, MRK-7.15_

  - [x] 12.8 Review against the steering files
    - Invoke the Reviewer agent on the whole change (the new crate, `merkle.mjs`, the `generate.mjs` edit and the `vectors.json` addition) against the steering files: product, language, structure, tech, testing, hashing and security. Pass the list of changed files from 12.7. Record each finding with its file path and line number.
    - _Requirements: MRK-6.1, MRK-6.2, MRK-6.3, MRK-6.4, MRK-6.5, MRK-6.6, MRK-6.7, MRK-6.9_

  - [x] 12.9 Fix the findings and re-run the checks
    - Fix every finding from 12.8 that applies, within the merkle-proofs scope. If a finding needs a change to the requirements, the design or the steering files, stop and ask the user instead of changing them.
    - Re-run 12.1 to 12.7 in full and show the outputs. Report any finding that was not fixed, with the reason.
    - _Requirements: MRK-6.13, MRK-7.15, MRK-7.16_

- [x] 13. Final checkpoint - Complete implementation
  - Ensure all tests pass, ask the user if questions arise.
  - Report the measured cost from 11.1, the per-binary pass counts from 12.3, and the Reviewer findings and how each was resolved. Leave everything uncommitted.

## Notes

- Every task is required. No task or sub-task is optional.
- Test-first order: each implementation task (4.1 stubs, 5.2, 6.2, 7.2, 8.2, 9.2) follows a task that writes its tests and shows them failing. The soundness properties 2, 4, 6 and 7 are written after the verifier exists, so task 11.6 breaks the code on purpose to show each can fail.
- The expected prefixes in MRK-7.7 to MRK-7.12 are never edited to match output. A disagreement means the generator or the Rust code is wrong.
- Decisions X1 to X6 from the design apply unchanged. X5 now uses `serde_json` as a development dependency in `merkle_vectors.rs`, by the user's decision (MRK-6.5 updated).
- The bit-flip property (MRK-1.8) is the costly one. If its debug run is slow, stop and ask the user. Do not change the requirement or weaken the property silently.
- The crate is not committed, so temporary breaks are undone by restoring a saved copy and comparing with `cmp`, not by `git`.
- The module helps detect tampering. A proof that checks out against a digest shows a revision is in the journal that produced the digest. It does not prevent a rewrite of history, and once a digest is confirmed by an anchor a rewrite cannot go without being detected.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["2.1"] },
    { "id": 3, "tasks": ["2.2"] },
    { "id": 4, "tasks": ["2.3"] },
    { "id": 5, "tasks": ["2.4"] },
    { "id": 6, "tasks": ["2.5"] },
    { "id": 7, "tasks": ["2.6"] },
    { "id": 8, "tasks": ["4.1"] },
    { "id": 9, "tasks": ["4.2"] },
    { "id": 10, "tasks": ["5.1"] },
    { "id": 11, "tasks": ["5.2"] },
    { "id": 12, "tasks": ["6.1"] },
    { "id": 13, "tasks": ["6.2"] },
    { "id": 14, "tasks": ["7.1"] },
    { "id": 15, "tasks": ["7.2"] },
    { "id": 16, "tasks": ["8.1"] },
    { "id": 17, "tasks": ["8.2"] },
    { "id": 18, "tasks": ["9.1"] },
    { "id": 19, "tasks": ["9.2"] },
    { "id": 20, "tasks": ["11.1"] },
    { "id": 21, "tasks": ["11.2"] },
    { "id": 22, "tasks": ["11.3"] },
    { "id": 23, "tasks": ["11.4"] },
    { "id": 24, "tasks": ["11.5"] },
    { "id": 25, "tasks": ["11.6"] },
    { "id": 26, "tasks": ["11.7"] },
    { "id": 27, "tasks": ["12.1"] },
    { "id": 28, "tasks": ["12.2"] },
    { "id": 29, "tasks": ["12.3"] },
    { "id": 30, "tasks": ["12.4", "12.5", "12.6", "12.7"] },
    { "id": 31, "tasks": ["12.8"] },
    { "id": 32, "tasks": ["12.9"] }
  ]
}
```
