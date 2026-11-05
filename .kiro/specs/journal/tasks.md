# Implementation Plan: Journal

## Overview

Rust, in `skeleton/crates/kyrbeis-ledger`, following design.md. Each task writes its tests first, then the code that makes them pass, and ends with one `cargo test -p kyrbeis-ledger`. Every file stays at or under 280 lines. `kyrbeis-hash`, `skeleton/vectors/vectors.json` and `skeleton/packages` never change. Property tests run 256 or more cases, carry `// proves JRN-n`, and keep seeds in `tests/regressions/`. Test files are named in design.md (Testing Strategy).

## Tasks

- [x] 1. Dependencies and domain values
  - [x] 1.1 Update `Cargo.toml` and add the test helpers
    - Move `serde_json` to `[dependencies]`; add dev-dependency `tokio` (`macros`, `rt`).
    - Write `tests/common/mod.rs`: strategies and the `Model`, which never calls `LedgerTip`.
    - _Requirements: JRN-12.2_
  - [x] 1.2 Write `tests/journal_types.rs`, then `domain/journal/{mod,ids,write,record,error}.rs`
    - Tests: `TableName` limits, `DocumentId` error passed on as `Hash`, `WriteOp` and `DocumentWrite`.
    - Add `pub mod journal;` to `domain/mod.rs`.
    - _Requirements: JRN-1.1, JRN-1.2, JRN-1.3, JRN-1.4_
  - [x] 1.3 Write property test for value validation
    - **Property 1: Value validation matches its definition**
    - **Validates: Requirements JRN-1.2, JRN-1.3**

- [x] 2. LedgerTip: commit and digest
  - [x] 2.1 Write `tests/journal_commit.rs` examples, then `preimage.rs`, `tip.rs`, `commit.rs`
    - Cover `new`, `restore`, `create_table`, `commit_block` (stage locally, touch `tree` last), leaf-hash inputs, versions, deletes.
    - _Requirements: JRN-2.1, JRN-3.1, JRN-4.1, JRN-4.2, JRN-5.1, JRN-6.1, JRN-6.2, JRN-6.3, JRN-7.1, JRN-9.1, JRN-9.2_
  - [x] 2.2 Write `tests/journal_hash.rs` examples, then `issue_digest`
    - Cover digest fields, `EmptyLedger`, tip unchanged, `Merkle` mapping.
    - _Requirements: JRN-8.1, JRN-8.2, JRN-8.3_

- [x] 3. Events and errors
  - [x] 3.1 Write `tests/journal_errors.rs`, then finish `JournalError` and event paths
    - One example per `JournalError` variant, one per adjacent pair in the JRN-10.5 order, `TableExists` leaves the tip unchanged.
    - Examples for `TableCreated` and for `BlockCommitted` with `RevisionAppended` in seq order.
    - _Requirements: JRN-7.2, JRN-7.3, JRN-7.4, JRN-9.3, JRN-10.1, JRN-10.2, JRN-10.3, JRN-10.4, JRN-10.5, JRN-11.1, JRN-11.2_

- [x] 4. Domain properties
  - [x] 4.1 Write property test for counters and versions
    - **Property 2: Counters and versions never skip**
    - **Validates: Requirements JRN-2.2, JRN-3.1, JRN-6.4**
  - [x] 4.2 Write property test for failing commits
    - **Property 3: A failing commit changes nothing**
    - **Validates: Requirements JRN-4.1, JRN-10.4**
  - [x] 4.3 Write property test for check order
    - **Property 4: The first failing check is the reported one**
    - **Validates: Requirements JRN-6.3, JRN-7.2, JRN-7.3, JRN-7.4, JRN-10.1, JRN-10.2, JRN-10.3, JRN-10.5**
  - [x] 4.4 Write property test for passing commits
    - **Property 5: A passing commit appends exactly its writes**
    - **Validates: Requirements JRN-4.2, JRN-5.1, JRN-6.1, JRN-6.2, JRN-7.1, JRN-11.2**
  - [x] 4.5 Write property test for leaf hashes
    - **Property 6: Leaf hashes follow the preimage rules**
    - **Validates: Requirements JRN-9.1, JRN-9.2, JRN-9.3, JRN-18.4**
  - [x] 4.6 Write property test for digests
    - **Property 7: A digest summarizes the whole journal**
    - **Validates: Requirements JRN-8.1, JRN-8.2**

- [x] 5. App layer: ports, handlers and memory adapters
  - [x] 5.1 Write `tests/app_commands.rs` examples, then `app/{mod,error,ports,commands}.rs` and `memory/{mod,journal,digests,support}.rs`
    - Ports include `create_table` on `JournalStore`; `AppError` with `Store(String)`; async handlers generic over ports.
    - Examples: `DigestCreated` saved once with the Digest (JRN-11.3), stale `first_seq` rejected with `writes` unchanged, each command, failure writes nothing.
    - Add `pub mod app;` and re-exports to `lib.rs`.
    - _Requirements: JRN-11.3, JRN-12.1, JRN-13.1, JRN-13.2, JRN-14.1, JRN-14.2, JRN-14.3, JRN-14.4, JRN-14.5, JRN-17.1_
  - [x] 5.2 Write `tests/app_queries.rs` examples, then `app/queries.rs`
    - `get_document`, `get_history`, `get_digest` (`UnknownDigest`), queries leave `writes` unchanged.
    - _Requirements: JRN-15.1, JRN-15.2, JRN-15.3, JRN-17.2_
  - [x] 5.3 Write `tests/app_proofs.rs` examples, then `app/proofs.rs`
    - Rebuild the tree from stored leaf hashes on each call, no cache; old digest still verifies after more commits; `ProofOutOfRange` cases.
    - _Requirements: JRN-16.1, JRN-16.2, JRN-16.3, JRN-16.4_

- [x] 6. App properties
  - [x] 6.1 Write property test for proofs
    - **Property 8: Every proof verifies against every later digest**
    - **Validates: Requirements JRN-16.1, JRN-16.2, JRN-18.3**
  - [x] 6.2 Write property test for out-of-range proofs
    - **Property 9: Out-of-range proof requests are refused**
    - **Validates: Requirements JRN-16.3**
  - [x] 6.3 Write property test for history and current document
    - **Property 10: History and current document match the commits**
    - **Validates: Requirements JRN-15.1, JRN-15.2**
  - [x] 6.4 Write property test for write counting
    - **Property 11: Writes are counted exactly**
    - **Validates: Requirements JRN-14.5, JRN-17.1, JRN-17.2**

- [x] 7. Layering smoke test
  - [x] 7.1 Write `tests/layering.rs`
    - Check that `domain/journal` imports no `app`, that `app` imports only allowed modules, that no `async`, clock or randomness appears in `domain/journal`, and that `Cargo.toml` adds only `serde_json` (runtime) and `tokio` (dev).
    - Check that every new file is at most 280 lines.
    - _Requirements: JRN-1.4, JRN-12.1, JRN-12.2, JRN-12.3_

- [x] 8. Final checks (LAST TASK: execution stops before this one)
  - [x] 8.1 Final checks
    - `cargo test --workspace`
    - `cargo clippy --workspace -- -D warnings`
    - `cargo fmt --check`
    - Line counts: every new or changed file at most 280 lines.
    - `git diff` on `skeleton/crates/kyrbeis-hash`, `skeleton/vectors/vectors.json` and `skeleton/packages` must be empty.
    - Run the Reviewer agent on the change.
    - _Requirements: JRN-12.3, JRN-18.1, JRN-18.2, JRN-18.5, JRN-18.6_

## Notes

- Every property task is required; none is optional.
- Test files and strategies are listed in design.md under Testing Strategy.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3", "2.1"] },
    { "id": 3, "tasks": ["2.2"] },
    { "id": 4, "tasks": ["3.1"] },
    { "id": 5, "tasks": ["4.1", "4.2", "4.3", "4.4", "4.5", "4.6", "5.1"] },
    { "id": 6, "tasks": ["5.2"] },
    { "id": 7, "tasks": ["5.3"] },
    { "id": 8, "tasks": ["6.1", "6.2", "6.3", "6.4", "7.1"] },
    { "id": 9, "tasks": ["8.1"] }
  ]
}
```
