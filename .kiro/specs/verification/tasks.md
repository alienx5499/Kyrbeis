# Implementation Plan: Verification

## Overview

Build `skeleton/crates/kyrbeis-verification`: pure domain, read-only service, memory-adapter tests, property tests, Postgres tamper harness. Each task writes tests first, then code. Paths are under `skeleton/crates/kyrbeis-verification/`; file names come from `design.md`.

**Execution starts only after headers-and-mirror is committed. The implementer stops before the task "Final checks"; that task is run separately.**

Rules: at the end of each task run only its test targets once (`cargo test -p kyrbeis-verification --test <name>`), then move on. A run that returns -1 with no output is a timeout: continue. No re-runs, no waiting checkpoints. Do not touch Existing_Crates, `skeleton/vectors/vectors.json` or `skeleton/packages`.

## Tasks

- [x] 1. Crate skeleton and layering test
  - [x] 1.1 Write `tests/layering.rs`, then create the crate
    - Test reads `Cargo.toml` and `src/` as text: no `[dependencies]` entry for `kyrbeis-pg` or `kyrbeis-mirror`; no `std::fs`, `std::net`, `async` or `tokio` in `src/domain`; docs say "without being detected" and "once confirmed".
    - Create `Cargo.toml` (dependencies and dev-dependencies as in design), `src/lib.rs`, empty `src/domain/mod.rs` and `src/app/mod.rs` with module docs.
    - Run: `--test layering`.
    - _Requirements: V-LAY.1, V-LAY.2, V-LAY.4, V-LAY.5, V-LAY.7_

- [x] 2. Domain types and report
  - [x] 2.1 Write `tests/domain_report.rs`, then add `config.rs`, `inputs.rs`, `finding.rs`, `report.rs`
    - Tests: `clean()` is true exactly when findings are empty; `complete()` is false with an incomplete check or `truncated`; sort by (seq, tree_size, digest id, kind); duplicates removed; `VerifyConfig` default is 6 hours.
    - Code: `VerifyConfig`, `HeaderOutcome`, `VerificationInputs`, `TamperFinding`, `IncompleteReason`, `IncompleteCheck`, `Report`, sort and dedupe.
    - Run: `--test domain_report`.
    - _Requirements: V-REP.1, V-REP.2, V-AMS.4, V3.3_

- [x] 3. Revision checks
  - [x] 3.1 Write `tests/domain_revisions.rs`, then add `revisions.rs`
    - Hand-built tests: edited bytes, edited stored leaf, column versus decoded field mismatch, undecodable body (`RevisionAltered`); gap (`RevisionMissing`); duplicate claimed seq (`RevisionInjected`); gap cap at 10 000 sets `truncated`; rows past the newest digest and mirror entry give no finding.
    - Code: leaf recompute, claimed-seq rules, gap enumeration with cap.
    - Run: `--test domain_revisions`.
    - _Requirements: V-ALT.1, V-ALT.2, V-GAP.1, V-GAP.2, V-GAP.3, V2.1_

- [x] 4. Digests, mirror and tip
  - [x] 4.1 Write `tests/domain_digests.rs`, then add `digests.rs`
    - Tests: root mismatch; fewer revisions than `tree_size` (expected root equals stored root); consistency failure marks the later digest once; V-GAP.4 `RevisionInjected{size_j}` only when no revision finding lies in `[size_j, size_i)`; mirror entry with no digest (`DigestMissing`); same size, different root (`DigestMismatch` with the mirror root as `actual_root`); `TipRegressed` with and without a covering mirror entry.
    - Code: rebuild roots from recomputed leaves, adjacent consistency proofs, mirror comparison, tip check, consistency-break localisation.
    - Run: `--test domain_digests`.
    - _Requirements: V-DIG.1, V-DIG.2, V-DIG.3, V-DIG.4, V-DMS.1, V-DMS.2, V-TIP.1, V-GAP.4, V2.1_

- [x] 5. Anchors, window and header incompletes
  - [x] 5.1 Write `tests/domain_anchors.rs`, then add `window.rs`, `anchors.rs`
    - Tests: real `confirmed.ots` against `block-358391.hex` passes, a changed digest gives `AnchorMismatch`; anchor root differs; unparseable proof; wrong height; non-confirmed anchor skips the proof; age at the Window adds nothing, one second over gives `AnchorMissing`; mirror `.ots` with no anchor row; earlier `issued_at` wins; unparseable `issued_at` is old; each of `NotFound`, `Disagree`, `Unavailable` gives one incomplete check and no finding.
    - Code: `window.rs`, `anchors.rs` steps 1 to 4, `AnchorMissing` rules, incomplete checks.
    - Run: `--test domain_anchors`.
    - _Requirements: V-ANC.1, V-ANC.2, V-ANC.3, V-ANC.4, V-AMS.1, V-AMS.2, V-AMS.3, V3.1, V3.2, V3.4, V2.2_

- [x] 6. Verify pipeline
  - [x] 6.1 Write `tests/domain_verify.rs`, then add `verify.rs`
    - Tests: untouched hand-built inputs are clean and complete; the same inputs twice give equal Reports; findings from several steps come out in V-REP.2 order; the `domain::verify` entry point appends no finding for an incomplete check.
    - Code: `verify()` runs revisions, digests, mirror, anchors, then sort and dedupe; re-export from `domain/mod.rs`.
    - Run: `--test domain_verify`.
    - _Requirements: V-REP.1, V-REP.2, V-REP.3, V3.4_

- [x] 7. Service with memory adapters and counters
  - [x] 7.1 Write `tests/app_service.rs` and `tests/support/{counting,headers,build}.rs`, then add `error.rs`, `ports.rs`, `readonly.rs`
    - Support: counting wrappers (reads and writes), `ScriptedHeaders`, `FixedClock`, `build.rs` driving `commit_block`, `issue_digest` and `MemoryMirror`.
    - Tests: after a run, writes are 0 and reads above 0.
    - Code: `JournalRead`, `DigestRead`, `AnchorRead`, `MirrorRead`, `HeaderRead`, wrappers, `VerifyError { Port, BadClock }`.
    - Run: `--test app_service`.
    - _Requirements: V1.1, V1.2, V-LAY.1, V-LAY.3, V-TST.3_

  - [x] 7.2 Write `tests/app_headers.rs`, then add `collect.rs` and `run.rs`
    - Tests: the header mapping table (strings from `HeaderError::text()`); incomplete checks leave `complete()` false and add no finding; `Store("db down")` returns `VerifyError::Port` and no Report; bad clock gives `BadClock`; one header fetch per distinct confirmed height.
    - Code: `collect.rs`, `run.rs` `verify_ledger`.
    - Run: `--test app_headers`.
    - _Requirements: V3.1, V3.2, V3.3, V3.4, V-REP.4, V1.1, V-TST.3_

- [x] 8. Property tests
  - [x] 8.1 Write `tests/props_clean.rs` and `tests/support/strategies.rs`
    - **Property 1: A ledger built through the real handlers is clean.**
    - 256 cases, `FileFailurePersistence::Direct("tests/regressions/props_clean.txt")`, tag `// proves V-REP`.
    - **Validates: Requirements V-REP.1, V-TST.2**

  - [x] 8.2 Write `tests/props_flip.rs`
    - **Property 2: Any single byte flip is found.** Flip one byte of `canonical_bytes` or `leaf_hash`; at least one finding, including `RevisionAltered` for that seq. Tag `// proves V2`, regression file `tests/regressions/props_flip.txt`.
    - **Validates: Requirements V2.1, V-ALT.1, V-TST.2**

  - [x] 8.3 Write `tests/props_deterministic.rs`
    - **Property 3: The Report is deterministic.** Mutated inputs run twice give equal Reports, sorted and deduplicated. Tag `// proves V-REP`, regression file `tests/regressions/props_deterministic.txt`.
    - **Validates: Requirements V-REP.2, V-REP.3, V-TST.2**

  - Run once after 8.3: `--test props_clean --test props_flip --test props_deterministic`. Fix domain code if a property fails; keep the seed file.
    - _Requirements: V-TST.2, V-TST.7_

- [x] 9. Postgres tamper harness and threat-table tests
  - [x] 9.1 Write `tests/pg_clean.rs`, then add `tests/support/{pg,fixtures,tamper}.rs`
    - `pg.rs`: `test_pool()` skips without `DATABASE_URL`; `fresh_ledger()`; UUID-shaped `IdGenerator`.
    - `fixtures.rs`: read both fixtures from `CARGO_MANIFEST_DIR`; `anchor_for(root)` re-roots the proof; `MemoryHeaders`: block 358391.
    - `tamper.rs`: one transaction (lock timeout, advisory lock, `session_replication_role = replica`, attack SQL, commit); one fixed-key pg_advisory_xact_lock taken inside the transaction after the lock timeout, so nextest processes serialise; `purge` before assertions.
    - Test `no_tampering`: clean and complete Report.
    - Run: `--test pg_clean`.
    - _Requirements: V-THR.1, V-THR.2, V-TST.4, V-TST.5, V-TST.6_

  - [x] 9.2 Write `tests/pg_revisions.rs`
    - Tests `edit_one_revision_data`, `delete_revision_in_middle`, `insert_revision_in_middle`, `cut_newest_revisions_off_tail`, each asserting the exact findings in the design's threat table.
    - Run: `--test pg_revisions`.
    - _Requirements: V-THR.1, V-ALT.1, V-GAP.1, V-GAP.2, V-DIG.2, V-DIG.3, V-TIP.1_

  - [x] 9.3 Write `tests/pg_rows.rs`
    - Tests `delete_anchor_rows` and `delete_digest_rows` (anchors deleted before digests), exact findings from the table.
    - Run: `--test pg_rows`.
    - _Requirements: V-THR.1, V-AMS.1, V-AMS.2, V-DMS.1_

  - [x] 9.4 Write `tests/pg_rewrite.rs`
    - Tests `rewrite_journal_and_recompute_digests` (empty mirror, then filled mirror) and `rewrite_database_and_mirror_inside_window` (asserts clean and complete; comment names the residual risk: a rewrite before an anchor is confirmed is not detected).
    - Run: `--test pg_rewrite`.
    - _Requirements: V-THR.1, V-ANC.2, V-ANC.3, V-DMS.2, V2.2_

- [x] 10. Final checks
  - [x] 10.1 Final checks
    - Run `docker compose up -d` for Postgres and set `DATABASE_URL`.
    - Run `cargo test --workspace`; then run it a second time on the same database.
    - Run `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`.
    - Check line counts: every new file at most 280 lines.
    - Run `git diff` on the protected paths: `kyrbeis-hash`, `-ledger`, `-ots`, `-anchoring`, `-pg`, the headers-and-mirror crates (`kyrbeis-btc-headers`, `kyrbeis-mirror`), `skeleton/vectors/vectors.json`, `skeleton/packages`. Expect no diff.
    - Invoke the Reviewer agent on the change.
    - _Requirements: V-LAY.4, V-LAY.6, V-TST.4, V-THR.1_

## Notes

- Execution starts only after headers-and-mirror is committed. The implementer stops before "Final checks".
- No optional `*` tasks in this plan.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["2.1"] },
    { "id": 2, "tasks": ["3.1"] },
    { "id": 3, "tasks": ["4.1"] },
    { "id": 4, "tasks": ["5.1"] },
    { "id": 5, "tasks": ["6.1"] },
    { "id": 6, "tasks": ["7.1"] },
    { "id": 7, "tasks": ["7.2"] },
    { "id": 8, "tasks": ["8.1"] },
    { "id": 9, "tasks": ["8.2"] },
    { "id": 10, "tasks": ["8.3"] },
    { "id": 11, "tasks": ["9.1"] },
    { "id": 12, "tasks": ["9.2", "9.3", "9.4"] },
    { "id": 13, "tasks": ["10.1"] }
  ]
}
```
