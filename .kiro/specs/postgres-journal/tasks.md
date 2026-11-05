# Implementation Plan: postgres-journal

## Overview

Build `kyrbeis-pg` in small steps. Each task writes its tests first, then the code that satisfies them.

Run rule (applies to every task): at the end of a task, run only that task's test targets once, then move on. If `DATABASE_URL` is unset, database tests print "skipped", which is fine. If a run returns -1 with no output, treat it as a timeout and continue. Do not re-run.

## Tasks

- [x] 1. Crate scaffold and test helper
  - [x] 1.1 Create `skeleton/crates/kyrbeis-pg` and add it to the workspace
    - Dependencies: `kyrbeis-ledger`, `kyrbeis-hash`, `serde_json`, `tokio`, `sqlx` (features per PGJ-1.1), plus `sha2` for the lock key (design gap in PGJ-1.1)
    - Dev-dependencies: `proptest`, `tokio` test features
    - Write `skeleton/docker-compose.yml`, `lib.rs` crate docs (local start, honest limit), empty module files
    - `connect()` reads `DATABASE_URL` only; `migrate` is async
    - _Requirements: PGJ-1.1, PGJ-1.2, PGJ-1.3, PGJ-1.4, PGJ-2.1, PGJ-2.2, PGJ-2.3, PGJ-2.4, PGJ-8.1, PGJ-8.2_
  - [x] 1.2 Write `tests/common/mod.rs`
    - `test_pool` (skips when `DATABASE_URL` is unset), `fresh_ledger`, shared write generators
    - _Requirements: PGJ-17.2, PGJ-17.3_

- [x] 2. Migration and triggers
  - [x] 2.1 Write `tests/migration.rs` and `tests/triggers.rs`, then `migrations/0001_init.sql`
    - Tests: migrate twice succeeds; UPDATE/DELETE/TRUNCATE rejected on the four tables; outbox second ack rejected, delete rejected
    - SQL: tables, keys, checks, foreign keys, triggers
    - _Requirements: PGJ-3.1, PGJ-3.2, PGJ-4.1, PGJ-4.2, PGJ-5.1, PGJ-5.2, PGJ-6.1, PGJ-6.2, PGJ-7.1, PGJ-7.2, PGJ-7.3, PGJ-20.1_

- [x] 3. Pure code
  - [x] 3.1 Write `tests/props_pure.rs`, then `error.rs`, `hex.rs`, `lock.rs` (`lock_key` only), `rows.rs`, `events.rs`
    - Include a known-answer test for `lock_key`
    - _Requirements: PGJ-9.1, PGJ-14.1, PGJ-16.1, PGJ-16.2_
  - [x] 3.2 Property test: event encoding round trip
    - **Property 2: Event encoding round trip**
    - **Validates: PGJ-14.1, PGJ-14.2**
    - 256 cases, `// proves PGJ-14`
  - [x] 3.3 Property test: lock key depends only on the ledger id
    - **Property 6: Lock key depends only on the ledger id**
    - **Validates: PGJ-9.1**
  - [x] 3.4 Unit tests for row conversion and decode failures
    - Negative bigint, wrong hash length, bad hex, unknown kind
    - _Requirements: PGJ-16.1, PGJ-16.2_

- [x] 4. PgJournalStore: ledger, table and read methods
  - [x] 4.1 Write `tests/journal_store.rs` cases, then `journal.rs`
    - Cases: create ledger twice, create table twice with outbox rows, unknown ledger, `load_tip` after restart, empty and inverted ranges
    - Implement `create_ledger`, `create_table`, `load_tip`, `revisions`; `insert_events` in `outbox.rs`
    - _Requirements: PGJ-11.1, PGJ-11.2, PGJ-11.3, PGJ-11.4, PGJ-12.1, PGJ-12.2, PGJ-14.3_
  - [x] 4.2 Property test: revision range reads
    - **Property 4: Revision range reads**
    - **Validates: PGJ-11.3**
    - Add to `journal_store.rs`, seeded, `// proves PGJ-11`

- [x] 5. append_block
  - [x] 5.1 Write stale-block, atomicity and concurrency tests, then `begin_locked` in `lock.rs` and `block.rs`
    - Tests: behind `first_seq`, behind `height`, nothing written; failure mid-block rolls back all rows; unknown ledger; two tasks of 25 blocks give seqs and heights `0..50`
    - _Requirements: PGJ-9.1, PGJ-9.2, PGJ-9.3, PGJ-9.4, PGJ-10.1, PGJ-19.1, PGJ-19.2_

- [x] 6. Digests and outbox
  - [x] 6.1 Write `tests/digest_outbox.rs` digest cases, then `digests.rs`
    - Cases: save, list ascending, get unknown, duplicate `tree_size` fails and adds no outbox row
    - _Requirements: PGJ-13.1, PGJ-13.2, PGJ-13.3, PGJ-20.2_
  - [x] 6.2 Write outbox cases, then `PgOutbox` poll and ack
    - Cases: `DigestCreated` after `issue_digest`, limit 0, limit cap, ack hides, second ack unchanged
    - _Requirements: PGJ-15.1, PGJ-15.2, PGJ-15.3, PGJ-15.4, PGJ-20.3_
  - [x] 6.3 Property test: outbox order and acknowledgement
    - **Property 5: Outbox order and acknowledgement**
    - **Validates: PGJ-14.3, PGJ-15.1, PGJ-15.3, PGJ-15.4**

- [x] 7. Equivalence and proofs
  - [x] 7.1 Write `tests/equivalence.rs`, fixing any adapter gaps it finds
    - Handlers on Postgres vs Memory_Adapters; `load_tip` equal after a fixed command set
    - _Requirements: PGJ-18.1_
  - [x] 7.2 Property test: equivalence with the memory adapters
    - **Property 3: Equivalence with the memory adapters**
    - **Validates: PGJ-9.2, PGJ-11.1, PGJ-18.2**
    - Valid and invalid blocks, 32 seeded cases, seeds in `tests/regressions/`
  - [x] 7.3 Property test: revision storage round trip
    - **Property 1: Revision storage round trip**
    - **Validates: PGJ-5.3, PGJ-5.4**
  - [x] 7.4 Write `tests/proofs.rs`
    - `prove_inclusion` and `prove_consistency` over Postgres verify
    - _Requirements: PGJ-20.4_

- [x] 8. Final checks
  - Do not start this task until tasks 1 to 7 are done.
  - `docker compose up` for `skeleton/docker-compose.yml`, then `cargo test --workspace` with `DATABASE_URL` set to the local service
  - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`
  - Line counts: no source file over 280 lines
  - `git diff` on `kyrbeis-hash`, `kyrbeis-ledger`, `skeleton/vectors/vectors.json`, `skeleton/packages` must be empty
  - Run a Reviewer agent pass
  - _Requirements: PGJ-1.2, PGJ-1.4, PGJ-17.1, PGJ-17.4_

## Notes

- Test sub-tasks are required, not optional.
- `DATABASE_URL` in the final run must point at the local compose service only.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["2.1", "3.1"] },
    { "id": 3, "tasks": ["3.2", "3.3", "3.4"] },
    { "id": 4, "tasks": ["4.1"] },
    { "id": 5, "tasks": ["4.2", "5.1"] },
    { "id": 6, "tasks": ["6.1"] },
    { "id": 7, "tasks": ["6.2"] },
    { "id": 8, "tasks": ["6.3", "7.1"] },
    { "id": 9, "tasks": ["7.2", "7.3", "7.4"] }
  ]
}
```
