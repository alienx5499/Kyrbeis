# Implementation Plan: Hash TypeScript Package

## Overview

Run tasks one at a time. Stop before "Final checks" and report to the user. In each task, write the tests first, then the code, then run the package tests as the last sub-step. Every file stays at most 280 lines (HTS-10.5). Do not edit `vectors.json`, `requirements.md`, `design.md` or anything under `skeleton/crates` (HTS-1.6). Design decisions T1 to T7 apply.

## Tasks

- [x] 1. Workspace, package config, bytes and hashes
  - [x] 1.1 Add the workspace and package files
    - Root `package.json`, `pnpm-workspace.yaml`, `.gitignore` entries, package `package.json`, `tsconfig.json`, `vitest.config.ts`; install dependencies.
    - _Requirements: HTS-1.1, HTS-1.2, HTS-1.3, HTS-1.4, HTS-1.5_
  - [x] 1.2 Write tests for hex and hashes
    - `tests/hex.test.ts`: bad hex and wrong-length hash examples, `emptyRoot` and `nodeHash` against the vectors, `leafHash` prefix byte.
    - Add `tests/support/vectors.ts` (T2) and `tests/support/prng.ts`.
    - _Requirements: HTS-2.6, HTS-2.8, HTS-5.2, HTS-5.3, HTS-5.4, HTS-7.2_
  - [x] 1.3 Write property test for hex round trip
    - **Property 1: Hex round trip**
    - **Validates: Requirements HTS-2.6, HTS-2.7**
    - Carry `// proves HTS-2`, 256 cases, fixed seed.
  - [x] 1.4 Implement `types.ts`, `errors.ts`, `bytes.ts`, `sha256.ts`, `hashes.ts`
    - Add `index.ts` exporting what exists so far.
    - _Requirements: HTS-2.1, HTS-2.2, HTS-2.3, HTS-2.5, HTS-5.1_
  - [x] 1.5 Run the package tests.

- [x] 2. Merkle root
  - [x] 2.1 Write tests for `merkleRoot`
    - `tests/merkle-root.test.ts`: empty and one-leaf cases, non-32-byte rejection, roots for n = 1 to 7 from the vectors (leaf = `leafHash` of the UTF-8 `input`).
    - _Requirements: HTS-2.8, HTS-5.5, HTS-5.6, HTS-7.4_
  - [x] 2.2 Write property test for the root model
    - **Property 4: Root agrees with an independent model**
    - **Validates: Requirements HTS-5.5, HTS-5.6**
    - Model is the RFC 9162 section 2.1.2 stack algorithm in the test. Carry `// proves HTS-5`.
  - [x] 2.3 Implement `merkle.ts` and export it
    - _Requirements: HTS-5.5, HTS-5.6_
  - [x] 2.4 Run the package tests.

- [x] 3. Canonical preimage
  - [x] 3.1 Write tests for the canonical writer
    - `tests/vectors.test.ts` (leaf and reject vectors, 64-character hash compare), `tests/canonical-errors.test.ts` (seven codes, boundary values, check order), `tests/canonical-format.test.ts` (sorting, escapes, raw characters, fixed top-level order).
    - _Requirements: HTS-3.1, HTS-3.2, HTS-3.3, HTS-3.4, HTS-3.5, HTS-3.6, HTS-3.7, HTS-4.1, HTS-4.2, HTS-4.3, HTS-4.4, HTS-4.5, HTS-4.6, HTS-7.1, HTS-7.3, HTS-8.1, HTS-8.2_
  - [x] 3.2 Implement `strings.ts`, `numbers.ts`, `json.ts`, `preimage.ts`
    - Export `canonicalPreimage` from `index.ts`.
    - _Requirements: HTS-3.1 to HTS-3.7, HTS-4.1 to HTS-4.6, HTS-2.4_
  - [x] 3.3 Run the package tests.

- [x] 4. Verifiers
  - [x] 4.1 Write the reference prover and tests
    - `tests/support/reference.ts` (recursive RFC 6962 `mth`, PATH, SUBPROOF over real leaves); `tests/verify-malformed.test.ts` (one case per malformed input); `tests/verify-valid.test.ts`; vector proof checks with one flipped path bit in `tests/vectors.test.ts`.
    - _Requirements: HTS-6.2, HTS-6.3, HTS-6.4, HTS-6.5, HTS-6.6, HTS-6.7, HTS-7.5, HTS-8.3_
  - [x] 4.2 Write property test for valid proofs
    - **Property 5: Valid proofs verify and any single change fails**
    - **Validates: Requirements HTS-6.1, HTS-6.7, HTS-6.9**
    - Sizes 1 to 64, all indices and old sizes. Carry `// proves HTS-6`.
  - [x] 4.3 Implement `sizes.ts` and `verify.ts`
    - Export both verifiers and `toHex`, `fromHex` from `index.ts`.
    - _Requirements: HTS-6.1 to HTS-6.8, HTS-2.4_
  - [x] 4.4 Run the package tests.

- [x] 5. Large identical-leaf trees
  - [x] 5.1 Write `tests/support/uniform.ts` and `tests/verify-large.test.ts`
    - Compare `uniform.ts` with `reference.ts` for n up to 64 first, then test sizes 2^32 + 1 and 2^40 at indices 0, floor(n/2) and n - 1.
    - _Requirements: HTS-6.8, HTS-8.4_
  - [x] 5.2 Write property test for huge trees
    - **Property 7: Huge identical-leaf trees verify**
    - **Validates: Requirements HTS-6.8, HTS-8.4**
    - One flipped bit must fail. Carry `// proves HTS-6`.
  - [x] 5.3 Fix `sizes.ts` or `verify.ts` only if a test here fails
    - _Requirements: HTS-6.8_
  - [x] 5.4 Run the package tests.

- [x] 6. Seeded property tests and fuzz
  - [x] 6.1 Write `tests/support/gen.ts`
    - `genPreimage`, `shuffleKeys`, `toNfd` as in the design; self-checks for at least 50 distinct values and for at least one case where `toNfd` changes a string.
    - _Requirements: HTS-9.1_
  - [x] 6.2 Write property test for key order
    - **Property 2: Canonical bytes ignore key order**
    - **Validates: Requirements HTS-3.2, HTS-9.2**
    - In `tests/properties-canonical.test.ts`. Carry `// proves HTS-3`.
  - [x] 6.3 Write property test for Unicode form
    - **Property 3: Leaf hash ignores Unicode form**
    - **Validates: Requirements HTS-3.3, HTS-9.3**
    - Same file. Carry `// proves HTS-3`.
  - [x] 6.4 Write property test for verifier totality
    - **Property 6: Verifiers are total**
    - **Validates: Requirements HTS-6.2 to HTS-6.6, HTS-9.4**
    - In `tests/properties-verify.test.ts`: edge-biased sizes, paths of 0 to 1,000 entries of 0 to 40 bytes. Carry `// proves HTS-6`.
  - [x] 6.5 Run the package tests.
    - _Requirements: HTS-9.1, HTS-9.5_

- [x] 7. Final checks
  - [x] 7.1 Run `pnpm -r typecheck`. _Requirements: HTS-10.1_
  - [x] 7.2 Run `pnpm -r test`. _Requirements: HTS-10.2_
  - [x] 7.3 Run `cargo test --workspace`. _Requirements: HTS-10.3_
  - [x] 7.4 Search Src for `node:` imports, `require`, `any`, `ts-ignore`, `ts-expect-error`, file system, network and `process` use. _Requirements: HTS-10.4_
  - [x] 7.5 Search `sizes.ts` and `verify.ts` for bit operators. _Requirements: HTS-6.8, HTS-10.4_
  - [x] 7.6 Count lines in every Package_Files entry. _Requirements: HTS-10.5_
  - [x] 7.7 Run `git diff` on `skeleton/vectors/vectors.json` and `skeleton/crates`. _Requirements: HTS-10.6, HTS-1.6_
  - [x] 7.8 Invoke the Reviewer agent on the whole change. _Requirements: HTS-10.1 to HTS-10.6_

## Notes

- Property sub-steps are not skippable here: the design lists seven properties and each must exist.
- The package detects mismatches and does not prevent rewrites.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3"] },
    { "id": 3, "tasks": ["1.4"] },
    { "id": 4, "tasks": ["1.5"] },
    { "id": 5, "tasks": ["2.1"] },
    { "id": 6, "tasks": ["2.2"] },
    { "id": 7, "tasks": ["2.3"] },
    { "id": 8, "tasks": ["2.4"] },
    { "id": 9, "tasks": ["3.1"] },
    { "id": 10, "tasks": ["3.2"] },
    { "id": 11, "tasks": ["3.3"] },
    { "id": 12, "tasks": ["4.1"] },
    { "id": 13, "tasks": ["4.2"] },
    { "id": 14, "tasks": ["4.3"] },
    { "id": 15, "tasks": ["4.4"] },
    { "id": 16, "tasks": ["5.1"] },
    { "id": 17, "tasks": ["5.2"] },
    { "id": 18, "tasks": ["5.3"] },
    { "id": 19, "tasks": ["5.4"] },
    { "id": 20, "tasks": ["6.1"] },
    { "id": 21, "tasks": ["6.2"] },
    { "id": 22, "tasks": ["6.3"] },
    { "id": 23, "tasks": ["6.4"] },
    { "id": 24, "tasks": ["6.5"] },
    { "id": 25, "tasks": ["7.1", "7.2", "7.3", "7.4", "7.5", "7.6", "7.7"] },
    { "id": 26, "tasks": ["7.8"] }
  ]
}
```
