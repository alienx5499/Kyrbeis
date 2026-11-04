# Requirements Document

## Introduction

This feature adds the TypeScript package `@kyrbeis/hash` in `skeleton/packages/hash` and the pnpm workspace around it. The package produces the same bytes and hashes as the Rust crates `kyrbeis-hash` and `kyrbeis-ledger`, so anyone can check a proof in a browser without trusting the Kyrbeis server.

`skeleton/vectors/vectors.json` is the single source of truth; the package only reads it. A proof that checks out shows a revision is in the journal behind a digest. It does not prevent a rewrite; once the digest is confirmed by an anchor, a rewrite cannot go without being detected.

The rules are fixed in `.kiro/steering/hashing.md` and the two Rust design files in `.kiro/specs/`.

## Glossary

- **Hash_Package**: The package `@kyrbeis/hash`.
- **Workspace**: The pnpm workspace at the repository root.
- **Vectors**: `skeleton/vectors/vectors.json`.
- **Preimage**: A `PreimageInput` value, the ten-field object of a revision.
- **Safe_Integer**: An integer whose absolute value is below 2^53.
- **Verifier**: `verifyInclusion` and `verifyConsistency`.
- **Src**: The files under `skeleton/packages/hash/src`.
- **Package_Files**: Every `.ts` file under `skeleton/packages/hash` except in `node_modules`.

## Requirements

### HTS-1: Workspace and package

**User Story:** As a maintainer, I want one small package in a pnpm workspace, so that checks run together.

#### Acceptance Criteria

1. THE Workspace SHALL contain `pnpm-workspace.yaml` listing `skeleton/packages/*` and `apps/*`, and a private root `package.json` with `packageManager` (pnpm) and scripts `test` and `typecheck` that run in every Workspace package.
2. THE Hash_Package SHALL be named `@kyrbeis/hash`, with `"type": "module"`, an `exports` map, and the scripts `test` (`vitest run`) and `typecheck` (`tsc --noEmit`).
3. THE Hash_Package SHALL have only the development dependencies `typescript` and `vitest`.
4. THE Hash_Package SHALL use a `tsconfig.json` with `strict`, `noUncheckedIndexedAccess`, target ES2022, and module and moduleResolution `NodeNext`, covering Src and tests.
5. THE `.gitignore` SHALL exclude `node_modules/` and `dist/` at any directory depth.
6. THE Hash_Package SHALL NOT modify the Vectors.

### HTS-2: Public API and errors

**User Story:** As a browser developer, I want a small, typed API with named errors, so that I need not read the source.

#### Acceptance Criteria

1. THE Hash_Package SHALL export types `Json`, `Meta`, `PreimageInput`, `InclusionProof` and `ConsistencyProof`. `Meta` and `PreimageInput` use Rust snake_case field names, `op` as `"put"` or `"delete"`, `meta.reason` as string or null, and `data` as `Json` or null.
2. THE `InclusionProof` SHALL have `leaf_index`, `tree_size` and `path: Uint8Array[]`, and THE `ConsistencyProof` SHALL have `old_size`, `new_size` and `path`, with numeric sizes and indices.
3. THE class `HashError` SHALL extend `Error` with a readonly `code` set to one of `FloatNotAllowed`, `IntegerOutOfRange`, `InvalidDocumentId`, `DataOnDelete`, `MissingDataOnPut`, `DuplicateKeyAfterNormalization` or `InvalidString`.
4. THE Hash_Package SHALL export `canonicalPreimage`, `leafHash`, `nodeHash`, `emptyRoot`, `merkleRoot`, `verifyInclusion`, `verifyConsistency`, `toHex` and `fromHex`, and no proof generator.
5. THE function `canonicalPreimage` SHALL return `Uint8Array` or throw `HashError`; `leafHash`, `nodeHash`, `emptyRoot` and `merkleRoot` SHALL return `Promise<Uint8Array>`; `verifyInclusion` and `verifyConsistency` SHALL return `Promise<boolean>`.
6. THE function `toHex` SHALL return lowercase hex. IF `fromHex` receives a string of odd length or with a character outside `0-9a-fA-F`, THEN it SHALL throw an `Error`.
7. FOR ALL byte arrays, `fromHex(toHex(bytes))` SHALL equal `bytes` (proves HTS-2).
8. IF `nodeHash` or `merkleRoot` receives a hash that is not 32 bytes, THEN it SHALL reject with a `RangeError`.

### HTS-3: Canonical bytes

**User Story:** As an auditor, I want the canonical bytes to match Rust exactly, so that my browser computes the same leaf hash.

#### Acceptance Criteria

1. THE function `canonicalPreimage` SHALL write RFC 8785 canonical JSON, UTF-8 encoded, with no whitespace.
2. THE function `canonicalPreimage` SHALL sort object keys in UTF-16 code-unit order.
3. THE function `canonicalPreimage` SHALL apply `normalize("NFC")` to every key and string in all Preimage fields and `data` before sorting and writing.
4. IF two keys of one object are equal after NFC normalisation, THEN `canonicalPreimage` SHALL throw `DuplicateKeyAfterNormalization`.
5. THE function `canonicalPreimage` SHALL write every key and string with `JSON.stringify`, so that escapes and raw characters (`/`, Devanagari) match Rust.
6. IF a key or string holds an unpaired surrogate, THEN `canonicalPreimage` SHALL throw `InvalidString`.
7. THE function `canonicalPreimage` SHALL throw on the first failed check, in this order: `document_id`, `op` with `data`, the integers `v`, `seq`, `block_height`, `version`, then `data` depth first in sorted key order (duplicate keys checked before descending), then the other strings.

### HTS-4: Numbers and field checks

**User Story:** As an auditor, I want the same inputs rejected as in Rust, so that no value hashes in one language only.

#### Acceptance Criteria

1. IF a number is non-integer, `NaN`, infinite or negative zero, THEN `canonicalPreimage` SHALL throw `FloatNotAllowed`.
2. IF an integer has an absolute value of 2^53 or more, THEN `canonicalPreimage` SHALL throw `IntegerOutOfRange`, for `v`, `seq`, `block_height`, `version` and numbers in `data`.
3. WHEN |integer| is at most 2^53 - 1, `canonicalPreimage` SHALL accept it and write plain decimal without plus sign or leading zeros.
3a. IF `v` is negative or above 2^32 - 1, or `seq`, `block_height` or `version` is negative, THEN `canonicalPreimage` SHALL throw `IntegerOutOfRange`, because Rust stores `v` as `u32` and the others as `u64`.
3b. IF `op` is neither `"put"` nor `"delete"`, THEN `canonicalPreimage` SHALL throw `TypeError`, because Rust's `op` enum has only those two values.
4. IF `document_id` is not a lowercase hyphenated UUID, THEN `canonicalPreimage` SHALL throw `InvalidDocumentId`.
5. IF `op` is `"delete"` and `data` is not null, THEN `canonicalPreimage` SHALL throw `DataOnDelete`.
6. IF `op` is `"put"` and `data` is null, THEN `canonicalPreimage` SHALL throw `MissingDataOnPut`.

Known difference: JavaScript cannot distinguish 1.0 from 1, so an integer-valued float that Rust rejects is accepted here as an integer; Rust rejects such data at write time, so no stored revision can hash differently.

### HTS-5: Hashes and Merkle root

**User Story:** As an auditor, I want the leaf, node and root hashes to match the Rust crates, so that I can recompute a digest.

#### Acceptance Criteria

1. THE Hash_Package SHALL compute SHA-256 only through `globalThis.crypto.subtle.digest`.
2. THE function `leafHash` SHALL return the 32-byte SHA-256 of byte `0x00` followed by the input bytes.
3. THE function `nodeHash` SHALL return the 32-byte SHA-256 of byte `0x01` followed by the left hash and the right hash.
4. THE function `emptyRoot` SHALL return the 32-byte SHA-256 of zero bytes.
5. WHEN `merkleRoot` receives an empty list, THE Hash_Package SHALL return `emptyRoot()`. WHEN it receives one leaf hash, THE Hash_Package SHALL return it unchanged.
6. WHEN `merkleRoot` receives n leaf hashes with n above 1, THE Hash_Package SHALL return `nodeHash` of the root of the first k and the root of the remaining n - k, where k is the largest power of two strictly less than n.

### HTS-6: Verifiers

**User Story:** As an auditor, I want proof checking to give a plain yes or no for any input, so that a forged proof cannot crash my browser.

#### Acceptance Criteria

1. THE Verifier SHALL implement RFC 9162 sections 2.1.3.2 and 2.1.4.2 as `verify.rs` in `kyrbeis-ledger` does, combining hashes only through `nodeHash`.
2. THE Verifier SHALL return a boolean for every input and SHALL NOT throw or reject.
3. IF a size or index is not a safe integer or is negative, or a hash is not 32 bytes, THEN the Verifier SHALL return false.
4. IF `tree_size` is 0 or `leaf_index` is not below `tree_size`, THEN `verifyInclusion` SHALL return false.
5. IF `old_size` is 0 or above `new_size`, THEN `verifyConsistency` SHALL return false.
6. IF a path holds more than 65 hashes, THEN the Verifier SHALL return false before hashing.
7. WHEN `old_size` equals `new_size`, THE Verifier SHALL make `verifyConsistency` return true only for an empty path and equal roots.
8. THE Verifier SHALL give the Rust result for every size up to 2^53 - 1, including sizes above 2^32, without 32-bit bit operations on a size.
9. WHEN one byte of a valid proof's leaf, root or path hash changes, or one path hash is added or removed, THE Verifier SHALL return false (proves HTS-6).

### HTS-7: Vector tests

**User Story:** As a cross-platform developer, I want the shared vectors to prove the package equals Rust, so that disagreement fails a test.

#### Acceptance Criteria

1. FOR ALL `leaf_tests`, `canonicalPreimage` SHALL equal the UTF-8 bytes of `canonical`, and its `leafHash` SHALL equal all 64 hex characters of `expected_hash`.
2. THE tests SHALL check `emptyRoot()` against `empty_root` and `nodeHash(left_hash, right_hash)` against `node_test.expected_hash`.
3. FOR ALL `reject_tests`, `canonicalPreimage` SHALL throw a `HashError` whose `code` equals `expected_error`.
4. FOR ALL tree sizes n = 1 to 7, `merkleRoot` of the first n `merkle.leaves` hashes SHALL equal the `root` for n in `merkle.roots`, and each leaf SHALL equal `leafHash` of the UTF-8 bytes of its `input`.
5. FOR ALL `merkle.inclusion_proofs` and `merkle.consistency_proofs`, the Verifier SHALL return true with the stated roots and false after one bit of one path hash is flipped.

### HTS-8: Rule tests

**User Story:** As a maintainer, I want one named test per rule, so that a failure names the rule.

#### Acceptance Criteria

1. THE tests SHALL trigger each of the seven error codes and assert its `code`, assert 2^53 - 1 is accepted, and assert these are rejected: -2^53, `18.5`, `-0`, an uppercase `document_id`, an unpaired high surrogate, and two keys equal after NFC.
2. THE tests SHALL assert that U+1F600 sorts before U+E000, that tab, newline and U+001F are written as `\t`, `\n` and `\u001f`, and that `/` and a Devanagari word are written raw.
3. THE tests SHALL assert that each malformed proof returns false without throwing: size 0, index at or above size, path shorter or longer than required, path over 65 hashes, hash of the wrong length, and unequal roots with equal sizes.
4. THE tests SHALL check trees of identical leaves at sizes 2^32 + 1 and 2^40, using a proof built in the test, so that sizes above 2^32 run without a large list.

### HTS-9: Property tests

**User Story:** As a maintainer, I want generated inputs to test the package beyond the examples, so that key order and Unicode form cannot change a hash.

#### Acceptance Criteria

1. THE property tests SHALL use a seeded pseudo-random generator, run at least 256 cases per property, and generate at least 50 distinct Preimage values with strings, Safe_Integers, nested objects and arrays.
2. FOR ALL generated Preimage values, reordering the keys of every object SHALL NOT change the canonical bytes (proves HTS-3).
3. FOR ALL generated Preimage values, replacing strings and keys with their NFD form SHALL NOT change the leaf hash (proves HTS-3).
4. FOR ALL generated tree sizes in 0 to 2^53 - 1 or `NaN`, indices, and paths of 0 to 1,000 hashes of 0 to 40 bytes each, the Verifier SHALL return a boolean without throwing (proves HTS-6).
5. EACH property test SHALL carry a `// proves HTS-<n>` comment.

### HTS-10: Final checks

**User Story:** As a maintainer, I want the finish line written as checks, so that design and tasks cite them.

#### Acceptance Criteria

1. WHEN `pnpm -r typecheck` runs, THE Workspace SHALL report no errors.
2. WHEN `pnpm -r test` runs, THE Workspace SHALL report no failing test.
3. WHEN `cargo test --workspace` runs, THE Workspace SHALL pass all tests in `kyrbeis-hash` and `kyrbeis-ledger`.
4. THE Src SHALL contain no `node:` import, `require`, type `any`, `ts-ignore` or `ts-expect-error` comment, or file system, network or `process` use, checked by search.
5. THE Package_Files SHALL each be at most 280 lines.
6. WHEN done, THE Workspace SHALL show no `git diff` in `skeleton/vectors/vectors.json` or under `skeleton/crates`.
