# Implementation Plan: trust-fixes

## Overview

Items run in four groups, then a report, then "Final checks". Every item uses the same four steps (W1): write the named test; run it once and record the failing line in the Task_Report (if the behaviour already works, record a mutation run instead, W1.3); change the code; one passing run. Rules live in `requirements.md`, file lists in `design.md`. No commits. Leave no background job running at the end of any task (W3.5). T4 has no task.

## Tasks

- [x] 1. Security group (T1 to T3)
  - [x] 1.1 T1: write guard ignores case
    - Write `dangerous_writes_block_any_case`; run once, record the failing line.
    - Change `block_dangerous_writes.js`; one passing run.
    - _Requirements: W1, T1.1, T1.2, T1.3_
  - [x] 1.2 T2: reader rechecks every path
    - Add the four fixture cases to `redaction_cases.json`.
    - Write `reader_rechecks_every_path` and `hook_and_rust_agree_on_shared_cases` (JS and Rust sides); run once, record the failing lines.
    - Change the hook, add the `PathCheck` port and adapter, wire `main.rs`; update `hook_symlink_outside_repo_redacted` (D3) and the `replay` callers; one passing run.
    - _Requirements: W1, T2.1, T2.2, T2.3, T2.4_
  - [x] 1.3 T3: one token type per crate
    - Write `token_never_prints` in each crate; run once, record the failing line (or the mutation run if the types already hide the value).
    - Delete the duplicate token types and the conversions in both `main.rs`; one passing run.
    - _Requirements: W1, T3.1, T3.2, T3.3_
  - [x] 1.4 Group run
    - Run `pnpm test:all` once (Docker). Fix only what this group broke.

- [x] 2. Bugs group (T5 to T8, T14)
  - [x] 2.1 T5: home opens on a year with invoices
    - Write `home_defaults_to_newest_fy_with_invoices` and `fy_switcher_lists_years_with_invoices`; run once, record the failing lines.
    - Add `lib/fy.ts` and `FySwitch.tsx`, update `page.tsx`; one passing run, plus the existing request-cap test.
    - _Requirements: W1, T5.1, T5.2, T5.3, T5.4_
  - [x] 2.2 T6: losing concurrent write gets 409
    - Write `concurrent_commit_loser_gets_409` (Db_Test); run once, record the failing line (500).
    - Return `VersionConflict` in `kyrbeis-pg/src/block.rs`; update `append_block.rs` `stale()`; one passing run.
    - _Requirements: W1, T6.1, T6.2_
  - [x] 2.3 T7: header disagreement is typed
    - Write `header_disagreement_is_typed`; run once, record the failing line.
    - Add the two `AppError` variants (D1), update `collect.rs`, `http/error.rs`, and the `dual_fake.rs` and `dual_stub.rs` comparisons; one passing run.
    - _Requirements: W1, T7.1, T7.2, T7.3_
  - [x] 2.4 T8: loop failures reach the logs
    - Write `loop_failure_is_logged`; run once, record the failing line.
    - Add the job name and `eprintln!` in `runner.rs`, move `tracing` to dev-dependencies, update the `step` callers; one passing run.
    - _Requirements: W1, T8.1, T8.2_
  - [x] 2.5 T14: every tamper is a named finding
    - Write `extra_finding_field_accepted` first; run once. If console-kit or the verifier rejects an unknown field, stop and tell the user.
    - Find why expected and actual values are equal in `revisions.rs` `altered` and `digests.rs`; record the causes in the Task_Report.
    - Write `undecodable_row_is_a_named_finding`, `injected_revision_is_reported_as_injected` and `finding_fields_show_the_difference` (Db_Tests); run once, record the failing lines.
    - Change the code: `revisions_lenient` on both stores, `RevisionUndecodable` through domain, report sort key, `FindingJson`, console-kit types and `findings.ts`; fix injected and differing values; add the extra field only if allowed; one passing run of the three tests.
    - Rerun `scripts/tamper-hunt` with five passes of five; update `last-run.md`, including the one-line note that a tail insert stays unnamed.
    - _Requirements: W1, T14.1, T14.2, T14.3, T14.4, T14.5, T14.6_
  - [x] 2.6 Group run
    - Run `pnpm test:all` once (Docker). Fix only what this group broke.

- [x] 3. Structure group (T9 to T11)
  - [x] 3.1 T9: one revision-proof check
    - Write `revision_check_shared` (one table, both callers); run once, record the failing line.
    - Add `verifyRevision` to the Hash_Package, call it from `ProofPath` and the Verifier, rebuild `verify.html`; one passing run, plus `verify_html_is_up_to_date`.
    - _Requirements: W1, T9.1, T9.2, T9.3, T9.4_
  - [x] 3.2 T10: InvoiceDetail only renders
    - Write `invoice_detail_component_does_not_fetch`; run once, record the failing line.
    - Add `lib/invoiceDetail.ts`, make the component props-only, call the loader in the page, update the existing tests; one passing run.
    - _Requirements: W1, T10.1, T10.2_
  - [x] 3.3 T11: adapters stop reading the environment
    - Write `adapters_read_no_env`; run once, record the failing line.
    - Pass the URL as an argument to `connect` and `connect_sandbox_schema`, delete `from_env`, update `compose.rs` and the test callers; one passing run.
    - _Requirements: W1, T11.1, T11.2_
  - [x] 3.4 Group run
    - Run `pnpm test:all` once (Docker). Fix only what this group broke.

- [x] 4. Pins and hygiene group (T12, T13)
  - [x] 4.1 T12: duplication pins
    - Write `cross_zone_links_resolve`, `stable_matches_verifier_stable` (256 cases) and `paisa_fixture_shared` (Rust and TypeScript); run once, record the failing lines (or mutation runs for pins that already hold).
    - Add `ZONE_PATHS` to the Kit and import it in the three navs, export the verifier `stable`, add `skeleton/fixtures/money/paisa.json` and read it from both sides; one passing run.
    - _Requirements: W1, T12.1, T12.2, T12.3_
  - [x] 4.2 T13: hygiene
    - Write `unused_deps_removed` and `ci_uses_locked_and_node_pin` in `scripts/trust-fixes-hygiene.test.mjs`; run once, record the failing lines.
    - Run `cargo tree --target all -i` for `libsqlite3-sys` and `rsa`; if either is built, stop and tell the user. Otherwise remove the unused deps, add `audit.toml`, `--locked` in `ci.yml`, `.nvmrc` and `engines`; one passing run.
    - _Requirements: W1, T13.1, T13.2, T13.3, T13.4, T13.5, T13.6_
  - [x] 4.3 Group run
    - Run `pnpm test:all` once (Docker). Fix only what this group broke.

- [x] 5. Report to the user
  - Stop and send the per-item report: test names, first failing line, now passing, departures (including the T14 equal-value causes and the T13.5 `fmt` exemption).
  - Wait for the user before the next task.
  - _Requirements: W4.3_

- [x] 6. Final checks
  - Run `pnpm lint`, `pnpm test:all` (Docker), `pnpm test:hooks`, `pnpm test:scripts`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`, typecheck, the three builds.
  - Run `cargo audit` clean with `audit.toml`; check line counts (no file over 280); secret grep.
  - Invoke the Reviewer agent and report its findings.
  - _Requirements: W4.2_

## Notes

- Tests are not marked optional: every item is test first (W1).
- The design has no Correctness Properties section; the two property-style tests are named in their items.
- Tasks 5 and 6 are top-level only and stay out of the graph.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3"] },
    { "id": 3, "tasks": ["1.4"] },
    { "id": 4, "tasks": ["2.1"] },
    { "id": 5, "tasks": ["2.2"] },
    { "id": 6, "tasks": ["2.3"] },
    { "id": 7, "tasks": ["2.4"] },
    { "id": 8, "tasks": ["2.5"] },
    { "id": 9, "tasks": ["2.6"] },
    { "id": 10, "tasks": ["3.1"] },
    { "id": 11, "tasks": ["3.2"] },
    { "id": 12, "tasks": ["3.3"] },
    { "id": 13, "tasks": ["3.4"] },
    { "id": 14, "tasks": ["4.1"] },
    { "id": 15, "tasks": ["4.2"] },
    { "id": 16, "tasks": ["4.3"] }
  ]
}
```
