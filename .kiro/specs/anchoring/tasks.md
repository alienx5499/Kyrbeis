# Implementation Plan: Anchoring

## Overview

Language is Rust, as in the design. Per task: write its tests, then the code that satisfies them, then run only that task's test targets once and move on. Property tests are required (ANC-16.1). Task 9 "Final checks" holds all workspace-wide checks. **Execution stops before task 9.**

## Tasks

- [x] 1. Scaffold crates and workspace wiring
  - [x] 1.1 Create `kyrbeis-ots` and `kyrbeis-anchoring` with Cargo.toml and empty module trees
    - `http` feature in ots (off for anchoring), rustls only, no openssl; anchoring depends on ledger, hash, ots
    - Add the `kyrbeis-anchoring` dependency line to `kyrbeis-pg/Cargo.toml`
    - _Requirements: ANC-1.1, ANC-1.3, ANC-1.4, ANC-1.6_

- [x] 2. Fixtures (supplied by hand)
  - [x] 2.1 Add `kyrbeis-ots/tests/fixtures/README.md` and a `tests/common` constants module
    - The Implementer has no network access. The user must supply `pending.ots` and `confirmed.ots` for a known sha256, plus the block height and merkle root constants, and name the sources and licence in the README
    - Every fixture-dependent test below comes after this task and must skip with a clear message only if the files are absent
    - _Requirements: ANC-15.1, ANC-15.2_

- [x] 3. OTS parser, serializer, verifier
  - [x] 3.1 Errors, limits, varint, proof types
    - Tests first: `parse_errors.rs` for bad header, unknown op, truncation, trailing bytes, each limit
    - _Requirements: ANC-8.3, ANC-8.4, ANC-16.3_
  - [x] 3.2 `parse` and `serialize`
    - Tests: `parse_fixtures.rs`, `props_parse.rs`
    - _Requirements: ANC-8.1, ANC-8.2, ANC-8.5, ANC-8.6_
  - [x] 3.3 Property test: parser never panics
    - **Property 1: The parser never panics**
    - **Validates: Requirements ANC-8.5**
  - [x] 3.4 Property test: proof round trip
    - **Property 2: Proof round trip**
    - **Validates: Requirements ANC-8.6**
  - [x] 3.5 `verify`
    - Tests: `verify_fixtures.rs`, `props_verify.rs`
    - _Requirements: ANC-9.1, ANC-9.2_
  - [x] 3.6 Property test: verification follows the operations
    - **Property 3: Verification follows the operations**
    - **Validates: Requirements ANC-9.1, ANC-9.2**

- [x] 4. Calendar trait and client
  - [x] 4.1 `Calendar` trait, `Receipt`, and `CalendarClient` under feature `http`
    - Test first: `client_stub.rs` against a loopback stub, covering submit, no answer, no attestation yet, upgraded bytes, timeout, size limit, and the no-openssl check
    - _Requirements: ANC-10.1, ANC-10.2, ANC-10.3, ANC-10.4, ANC-10.5, ANC-10.6, ANC-1.3_
  - [x] 4.2 Add `live_calendar.rs`, marked `#[ignore]`
    - _Requirements: ANC-16.6_

- [x] 5. Anchoring domain
  - [x] 5.1 Types, events, errors, `time.rs`, `receipts.rs`
    - Tests first: time parsing examples, `props_receipts.rs`
    - _Requirements: ANC-14.3_
  - [x] 5.2 Property test: receipts round trip
    - **Property 12 (receipts part): Storage round trip**
    - **Validates: Requirements ANC-14.3**
  - [x] 5.3 `request` and `record_submission`
    - Tests: `domain_request.rs`, `domain_submission.rs`, `props_binding.rs`
    - _Requirements: ANC-2.1, ANC-2.2, ANC-2.5, ANC-2.6, ANC-3.1, ANC-3.2_
  - [x] 5.4 Property test: root binding
    - **Property 4: Root binding**
    - **Validates: Requirements ANC-3.1, ANC-3.2**
  - [x] 5.5 Property test: rejected command changes nothing
    - **Property 5: A rejected command changes nothing**
    - **Validates: Requirements ANC-2.5, ANC-2.6**
  - [x] 5.6 `upgrade` with header comparison
    - Tests: `domain_upgrade.rs` (fixture proof, mismatched and missing header), `props_confirm.rs`
    - _Requirements: ANC-2.3, ANC-4.1, ANC-5.1, ANC-5.2, ANC-5.5_
  - [x] 5.7 Property test: Confirmed is terminal
    - **Property 6: Confirmed is terminal**
    - **Validates: Requirements ANC-4.1, ANC-4.2**
  - [x] 5.8 Property test: confirmation implies a verified proof
    - **Property 7: Confirmation implies a verified proof**
    - **Validates: Requirements ANC-5.1, ANC-5.2, ANC-5.4, ANC-5.5**
  - [x] 5.9 `record_attempt_failure` and `mark_failed`
    - Tests: `domain_failure.rs`, `props_failure.rs`
    - _Requirements: ANC-2.4, ANC-6.1, ANC-6.2_
  - [x] 5.10 Property test: failure needs the whole budget
    - **Property 8: Failure needs the whole budget**
    - **Validates: Requirements ANC-6.2**

- [x] 6. App ports, memory adapters, worker
  - [x] 6.1 Ports and memory adapters (store, outbox, headers, calendar, `ManualClock`)
    - Tests first: store version conflict and round trip on memory
    - _Requirements: ANC-12.1, ANC-12.2, ANC-12.3_
  - [x] 6.2 Property test: stale versions conflict (memory)
    - **Property 11: Stale versions conflict**
    - **Validates: Requirements ANC-12.3**
  - [x] 6.3 Worker config, report, intake
    - Tests: `worker_intake.rs` (duplicate delivery, ack after save, version conflict)
    - _Requirements: ANC-11.1, ANC-11.2, ANC-11.4, ANC-16.4_
  - [x] 6.4 Property test: duplicate delivery is idempotent
    - **Property 10: Duplicate delivery is idempotent**
    - **Validates: Requirements ANC-11.2**
  - [x] 6.5 Worker submit step with gap
    - Tests: `worker_submit.rs` (calendar down keeps `Requested`, event unacknowledged), `props_gap.rs`
    - _Requirements: ANC-6.4, ANC-7.1, ANC-7.2, ANC-7.3, ANC-11.3_
  - [x] 6.6 Property test: submission gap
    - **Property 9: Submission gap**
    - **Validates: Requirements ANC-7.1, ANC-7.2, ANC-7.3**
  - [x] 6.7 Worker upgrade and fail steps
    - Tests: `worker_upgrade.rs` (Pending to Confirmed with fixture proof and header, wrong height refused, budget exhaustion to `Failed`)
    - _Requirements: ANC-5.1, ANC-5.2, ANC-6.3, ANC-11.1, ANC-16.4_

- [x] 7. kyrbeis-pg additions
  - [x] 7.1 Migration `0002_anchors.sql` with triggers
    - Test first: `anchor_triggers.rs`; print "skipped: DATABASE_URL not set" and return when unset
    - _Requirements: ANC-13.1, ANC-13.2, ANC-13.3, ANC-16.5_
  - [x] 7.2 `anchors.rs` with `PgAnchorStore`
    - Tests: `anchor_store.rs`, `props_anchor_roundtrip.rs`; valid UUID ids
    - _Requirements: ANC-14.1, ANC-14.2, ANC-14.3, ANC-14.4, ANC-16.7_
  - [x] 7.3 Property test: stale versions conflict (Postgres)
    - **Property 11: Stale versions conflict**
    - **Validates: Requirements ANC-14.2**
  - [x] 7.4 Property test: storage round trip (Postgres)
    - **Property 12: Storage round trip**
    - **Validates: Requirements ANC-14.3**
  - [x] 7.5 `anchor_outbox.rs` with `PgAnchorOutbox`
    - Test: `anchor_outbox.rs` (join gives the right ledger and digest id, ack hides the work)
    - _Requirements: ANC-11.1, ANC-14.1_
  - [x] 7.6 `lib.rs` exports and doc lines only
    - _Requirements: ANC-1.4, ANC-13.4_

- [x] 8. Docs and layering
  - [x] 8.1 Crate docs and `docs.rs` tests in both new crates
    - _Requirements: ANC-17.1, ANC-17.2, ANC-17.3_
  - [x] 8.2 `layering.rs` in anchoring
    - Scan domain for IO and async, app for concrete adapters, new files for length
    - _Requirements: ANC-1.1, ANC-1.2, ANC-1.6_

- [x] 9. Final checks
  - Not run during task execution; execution stops before this task.
  - Start the database with docker compose; run the workspace tests with `DATABASE_URL` set; run clippy with warnings denied; run the format check
  - Count lines in every new file (at most 280)
  - Confirm `git diff` is empty for `kyrbeis-hash`, `kyrbeis-ledger`, `skeleton/vectors/vectors.json`, `skeleton/packages`
  - Run the Reviewer agent
  - _Requirements: ANC-1.5, ANC-1.6, ANC-16.1_

## Notes

- Property tests are required (ANC-16.1), so no sub-task is marked optional.
- Each property test carries `// proves ANC-n` and keeps seeds in `tests/regressions/`.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["2.1"] },
    { "id": 2, "tasks": ["3.1"] },
    { "id": 3, "tasks": ["3.2"] },
    { "id": 4, "tasks": ["3.3", "3.4", "3.5"] },
    { "id": 5, "tasks": ["3.6", "4.1"] },
    { "id": 6, "tasks": ["4.2", "5.1"] },
    { "id": 7, "tasks": ["5.2", "5.3"] },
    { "id": 8, "tasks": ["5.4", "5.5", "5.6"] },
    { "id": 9, "tasks": ["5.7", "5.8", "5.9"] },
    { "id": 10, "tasks": ["5.10", "6.1"] },
    { "id": 11, "tasks": ["6.2", "6.3"] },
    { "id": 12, "tasks": ["6.4", "6.5"] },
    { "id": 13, "tasks": ["6.6", "6.7"] },
    { "id": 14, "tasks": ["7.1"] },
    { "id": 15, "tasks": ["7.2"] },
    { "id": 16, "tasks": ["7.3", "7.4", "7.5"] },
    { "id": 17, "tasks": ["7.6"] },
    { "id": 18, "tasks": ["8.1"] },
    { "id": 19, "tasks": ["8.2"] }
  ]
}
```
