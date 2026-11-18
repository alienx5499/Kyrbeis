# Implementation Plan: Structure Cleanup

> Stop before Final checks and send the report: per item, the test names, the first failing line, now passing, the jscpd numbers, and any departures. Do not commit. Run each test once with the narrowest target. Leave no background jobs running.

## Overview

Four groups (A hooks and Rust structure, B app boundaries, C web, D helpers and pins), then Final checks.

## Tasks

- [x] 1. S1: Hooks share one secret rule
  - [x] 1.1 Write `hooks_share_one_secret_rule`, `secret_name_table`, run once, record the failing line in the Task_Report. Also run jscpd once and record the 'before' duplication percentage.
  - [x] 1.2 Change the code until the tests can pass.
  - [x] 1.3 Run the same tests once and record the pass.
  - _Requirements: S1.1, S1.2, S1.3_

- [x] 2. S2: Ledger reads are one trait
  - [x] 2.1 Write `sandbox_and_backend_share_reads`, `handlers_take_narrow_traits`, run once, record the failing line in the Task_Report.
  - [x] 2.2 Change the code until the tests can pass.
  - [x] 2.3 Run the same tests once and record the pass.
  - _Requirements: S2.1 to S2.4_

- [x] 3. S3: Use cases leave the HTTP crate
  - [x] 3.1 Write `get_head_respects_tip_seq`, `digest_if_behind_skips_when_current`, `unknown_ledger_is_not_empty`, `foreign_anchor_filtered`, run once, record the failing line in the Task_Report.
  - [x] 3.2 Change the code until the tests can pass.
  - [x] 3.3 Run the same tests once and record the pass.
  - _Requirements: S3.1 to S3.4_

- [x] 4. S4: History reads one document
  - [x] 4.1 Write `get_history_reads_only_the_document`, `document_revisions_matches_full_scan`, run once, record the failing line in the Task_Report.
  - [x] 4.2 Change the code until the tests can pass.
  - [x] 4.3 Run the same tests once and record the pass.
  - _Requirements: S4.1, S4.2, S4.3_

- [x] 5. S5: Anchoring has its own errors
  - [x] 5.1 Ask the user to approve the new `AnchorError::FieldTooLong` variant (design S5); stop and ask if not approved.
  - [x] 5.2 Write `anchor_conflict_is_typed`, `upgrade_fault_is_typed`, `receipt_length_overflow_is_error`, run once, record the failing line in the Task_Report.
  - [x] 5.3 Change the code until the tests can pass.
  - [x] 5.4 Run the same tests once and record the pass.
  - [x] 5.5 `pnpm test:all` (needs Docker) to end Group A.
  - _Requirements: S5.1 to S5.4_

- [x] 6. S7: Invoice document layout leaves the domain
  - [x] 6.1 Write `invoice_domain_has_no_serde_json`, `document_bytes_unchanged`, run once, record the failing line in the Task_Report.
  - [x] 6.2 Change the code until the tests can pass.
  - [x] 6.3 Run the same tests once and record the pass.
  - _Requirements: S7.1 to S7.4_

- [x] 7. S8: One proof-bundle contract
  - [x] 7.1 Write `rust_and_web_bundles_identical`, run once, record the failing line in the Task_Report.
  - [x] 7.2 Change the code until the tests can pass.
  - [x] 7.3 Run the same tests once and record the pass.
  - _Requirements: S8.1, S8.2, S8.3_

- [x] 8. S9: Witness domain has no wire names
  - [x] 8.1 Write `witness_domain_has_no_wire_names`, run once, record the failing line in the Task_Report.
  - [x] 8.2 Change the code until the tests can pass.
  - [x] 8.3 Run the same tests once and record the pass.
  - [x] 8.4 `pnpm test:all` (needs Docker) to end Group B.
  - _Requirements: S9.1, S9.2_

- [x] 9. S10: Web components only render
  - [x] 9.1 Write `components_define_no_fetch`, `status_badge_single_source`, `smallest_covering_table`, run once, record the failing line in the Task_Report.
  - [x] 9.2 Change the code until the tests can pass.
  - [x] 9.3 Run the same tests once and record the pass.
  - [x] 9.4 `pnpm test:all` (needs Docker) to end Group C.
  - _Requirements: S10.1, S10.2, S10.3_

- [x] 10. S12: Shared helpers
  - [x] 10.1 Write `rfc3339_round_trip`, `hex_encode_matches_vectors`, run once, record the failing line in the Task_Report.
  - [x] 10.2 Change the code until the tests can pass.
  - [x] 10.3 Run the same tests once and record the pass.
  - _Requirements: S12.1 to S12.5_

- [x] 11. S13: Pins and notes
  - [x] 11.1 Write `oversize_body_without_length_rejected`, `fake_jcs_matches_leaf_tests`, `sandbox layering tests`, run once, record the failing line in the Task_Report.
  - [x] 11.2 Change the code until the tests can pass.
  - [x] 11.3 Run the same tests once and record the pass.
  - [x] 11.4 `pnpm test:all` (needs Docker) to end Group D.
  - _Requirements: S13.1 to S13.4_

- [x] 12. Final checks
  - Run `pnpm lint`.
  - Run `pnpm test:all` with Docker.
  - Run `pnpm test:hooks`.
  - Run `pnpm test:scripts`.
  - Run `cargo clippy --workspace -- -D warnings`.
  - Run `cargo fmt --check`.
  - Run the TypeScript typecheck.
  - Run the three builds.
  - Run `verify_html_is_up_to_date`.
  - Run `cargo audit` with `.cargo/audit.toml`.
  - Run jscpd and record the duplication percentage next to the 'before' number from 1.1.
  - Count lines in every changed file (max 280).
  - Grep the changes for secrets and em dashes.
  - Run the Reviewer agent and list its findings.
  - _Requirements: C.1 to C.9, W2.2, W2.4, W2.5_

## Notes

- Each item follows W1: failing test first, then the change, then one passing run.
- Group-end `pnpm test:all` runs are the only full runs (W2.2).

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3"] },
    { "id": 3, "tasks": ["2.1"] },
    { "id": 4, "tasks": ["2.2"] },
    { "id": 5, "tasks": ["2.3"] },
    { "id": 6, "tasks": ["3.1"] },
    { "id": 7, "tasks": ["3.2"] },
    { "id": 8, "tasks": ["3.3"] },
    { "id": 9, "tasks": ["4.1"] },
    { "id": 10, "tasks": ["4.2"] },
    { "id": 11, "tasks": ["4.3"] },
    { "id": 12, "tasks": ["5.1"] },
    { "id": 13, "tasks": ["5.2"] },
    { "id": 14, "tasks": ["5.3"] },
    { "id": 15, "tasks": ["5.4"] },
    { "id": 16, "tasks": ["5.5"] },
    { "id": 17, "tasks": ["6.1"] },
    { "id": 18, "tasks": ["6.2"] },
    { "id": 19, "tasks": ["6.3"] },
    { "id": 20, "tasks": ["7.1"] },
    { "id": 21, "tasks": ["7.2"] },
    { "id": 22, "tasks": ["7.3"] },
    { "id": 23, "tasks": ["8.1"] },
    { "id": 24, "tasks": ["8.2"] },
    { "id": 25, "tasks": ["8.3"] },
    { "id": 26, "tasks": ["8.4"] },
    { "id": 27, "tasks": ["9.1"] },
    { "id": 28, "tasks": ["9.2"] },
    { "id": 29, "tasks": ["9.3"] },
    { "id": 30, "tasks": ["9.4"] },
    { "id": 31, "tasks": ["10.1"] },
    { "id": 32, "tasks": ["10.2"] },
    { "id": 33, "tasks": ["10.3"] },
    { "id": 34, "tasks": ["11.1"] },
    { "id": 35, "tasks": ["11.2"] },
    { "id": 36, "tasks": ["11.3"] },
    { "id": 37, "tasks": ["11.4"] }
  ]
}
```
