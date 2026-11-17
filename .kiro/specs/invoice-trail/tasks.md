# Implementation Plan: Invoice Trail

## Overview

Build Invoice Trail in the order of the design: workspace wiring, domain (money, identifiers, tax, invoice, changes), application layer behind the Port, Ledger_Adapter, binary wiring, proof bundle, offline verifier, then the web app. Rust is the language of the `invoices` crate; TypeScript is the language of the verifier and the Web_App. In every task the tests come first, then the code that makes them pass. Requirement ids (I1 to I15) refer to `requirements.md`; property numbers refer to `design.md`.

## Execution notes

These apply to every task and are not repeated inside tasks.

- Run each task's tests once, with the narrowest target that covers them (one module of the crate's test binary, or one package).
- A run that returns -1 with no output is a timeout. Start it once in the background, read the result, and move on.
- If a permission rule blocks a write, stop and tell the user the path and the exact content that was blocked.
- No extra re-runs, no "show it failing" steps, and no checkpoints that wait for the user.
- Test names must match the names in `requirements.md` and `design.md`.
- Follow the file layout in `design.md`. Every file is at most 280 lines.
- Nothing under `skeleton/`, `apps/agent-witness` or `.kiro/agents` changes. The skeleton is read for reference only.
- No secret-looking value anywhere, including fixtures: no key, token, password, credentialed database URL, email address or personal path.
- The executor MUST STOP before starting "Final checks" and send the user a report (see the stop point task).
- The two open confirmations in `design.md` (export issues a missing digest only with a token, as a separate command; the newest proof loads with the page and older ones on click) follow the design as written unless the user says otherwise.

## Tasks

- [x] 1. Workspace wiring and crate skeleton
  - [x] 1.1 Write the structure tests `repo_edits_present`, `no_skeleton_crate_dependency` and `files_at_most_280_lines` in `apps/invoice-trail/crates/invoices/tests/structure.rs`, and the `env_example` module
    - `repo_edits_present` checks the entries named in 1.2
    - `files_at_most_280_lines` covers the crate, web and verifier sources
    - The `env_example` test checks the empty `INVOICE_TRAIL_LEDGER_ID=` line and that no line has a value
    - _Requirements: I13.2, I15.4, I15.5, I15.8_
  - [x] 1.2 Add the repo edits
    - Root `Cargo.toml` members, `pnpm-workspace.yaml` (web and verifier packages), `Dockerfile` copy line, `.env.example` line
    - _Requirements: I13.2, I15.8_
  - [x] 1.3 Create the `invoices` crate skeleton
    - `Cargo.toml` (no crate from `skeleton/crates`, no `uuid`), `lib.rs`, `main.rs` stub, empty modules `domain`, `app`, `adapters`, `tests/main.rs`, `tests/regressions/`
    - Deny `clippy::float_arithmetic`
    - _Requirements: I6.6, I15.1, I15.4_

- [x] 2. Money
  - [x] 2.1 Write tests `amount_above_2_pow_53_rejected`, `three_decimal_places_rejected` and `no_float_in_source` in `tests/money.rs`, and property tests Property 4 and Property 5
    - **Property 4: Amount text round trip**
    - **Property 5: Out-of-range amounts are rejected**
    - 256 cases each, tags `// proves I6`, seeds in `tests/regressions/`
    - **Validates: Requirements I6.3, I6.4, I6.7**
    - _Requirements: I6.2, I6.3, I6.4, I6.6, I6.7, I6.8_
  - [x] 2.2 Implement `domain/money.rs` and `domain/error.rs`
    - `Paisa(i64)`, `Bps(u32)`, parse and print, one named error per rejection
    - _Requirements: I6.1, I6.2, I6.3, I6.4, I6.5_

- [x] 3. GSTIN, date and number
  - [x] 3.1 Write test `malformed_gstin_rejected` in `tests/gstin.rs`, with fake GSTIN fixtures, plus tests for Financial_Year (April to March) and invoice number characters
    - Cover an optional buyer GSTIN
    - _Requirements: I7.1, I7.2, I7.3, I4.4_
  - [x] 3.2 Implement `domain/gstin.rs`, `domain/fy.rs` and `domain/number.rs`
    - _Requirements: I4.1, I7.1, I7.2, I7.3_

- [x] 4. Tax and invoice
  - [x] 4.1 Write tests `intra_state_uses_cgst_sgst`, `inter_state_uses_igst` and `totals_exact_to_the_paisa` in `tests/tax.rs`, and property tests Property 1 and Property 2
    - **Property 1: Tax heads follow the place of supply**
    - **Property 2: Totals are exact**
    - 256 cases each, tags `// proves I1` and `// proves I2`
    - **Validates: Requirements I1.1, I1.2, I2.1, I2.2, I2.3, I2.4**
    - `totals_exact_to_the_paisa` uses a line whose tax rounds at half a paisa
    - _Requirements: I1.3, I2.5_
  - [x] 4.2 Implement `domain/tax.rs` (the single `div_round_half_up`), `domain/invoice.rs` and `domain/json.rs`
    - `Invoice`, `Line`, `Totals`, `Status`, `build()`, document body conversion with paisa strings
    - _Requirements: I1.1, I1.2, I2.1, I2.2, I2.3, I6.5_

- [x] 5. Identifiers and index
  - [x] 5.1 Create `apps/invoice-trail/verifier/fixtures/ids.json` (inputs and expected UUIDs) and write tests `invoice_id_is_valid_uuid` and `index_id_matches_vectors` in `tests/ids.rs`, plus property test Property 7
    - **Property 7: Ids are valid and deterministic**
    - 256 cases, tag `// proves I4`
    - **Validates: Requirements I4.1, I4.2**
    - _Requirements: I4.1, I4.2, I9.1_
  - [x] 5.2 Implement `domain/ids.rs` and `domain/index.rs`
    - `uuid_from_sha256`, `invoice_id`, `index_id`, `IndexEntry`, `Index` push and replace, 5000-entry cap
    - _Requirements: I4.2, I9.1_

- [x] 6. Edits, cancellations and credit notes (domain)
  - [x] 6.1 Write tests `invoice_number_immutable`, `cancelled_invoice_not_editable` and `credit_note_negative_paisa_exact` in `tests/changes.rs`, plus property test Property 3
    - **Property 3: Credit note mirrors the original**
    - 256 cases, tag `// proves I5`
    - **Validates: Requirements I5.2**
    - _Requirements: I4.1, I5.1, I5.2, I5.4_
  - [x] 6.2 Implement `domain/change.rs` and `domain/credit_note.rs`
    - `Change{reason, editor}` validation, edit and cancel rules, negation of a built invoice, no delete operation
    - _Requirements: I3.1, I3.2, I4.1, I5.1, I5.2, I5.3_

- [x] 7. Port, fake and configuration
  - [x] 7.1 Write the in-memory fake Port as `app/fake.rs` behind `test-support`, and tests `write_without_config_writes_nothing` and `token_never_in_output` in `tests/config.rs`
    - The fake enforces create-only, `expected_version`, atomic blocks and versions from 0, and counts calls per method
    - The tests check every missing variable is named, nothing is requested and nothing is written
    - _Requirements: I8.3, I13.3, I13.4_
  - [x] 7.2 Implement `app/port.rs`, `app/config.rs` and `adapters/token.rs`
    - `Port`, view structs, `PortError`; `Config::from_env` with a lookup closure; `Token` prints `[redacted]`
    - _Requirements: I13.1, I13.3, I13.4, I15.1_

- [x] 8. Commands
  - [x] 8.1 Write tests `duplicate_number_same_fy_rejected`, `index_updated_in_same_block_as_invoice` and a business-create test in `tests/ledger_layout.rs` against the fake Port
    - Include the same number accepted in the next Financial_Year and `IndexFull`
    - _Requirements: I4.2, I4.3, I4.4, I8.1, I8.2, I9.2, I9.5_
  - [x] 8.2 Implement `app/business.rs` and `app/issue.rs`
    - Table `exists` counts as created; pre-read of the derived id; invoice and index in one block
    - _Requirements: I4.3, I8.1, I8.2, I9.1, I9.2, I12.1_
  - [x] 8.3 Write tests `edit_without_reason_rejected`, `cancel_without_reason_rejected`, `edit_reads_stored_version`, `stale_version_rejected` and `request_counts_match_design` in `tests/changes_app.rs`, plus property test Property 6
    - **Property 6: Blank reasons write nothing**
    - 256 cases, tag `// proves I3`
    - **Validates: Requirements I3.1**
    - Each rejection test also checks that nothing was written
    - _Requirements: I3.1, I3.3, I5.1, I8.3, I8.4, I15.6_
  - [x] 8.4 Implement `app/edit.rs`, `app/cancel.rs` and `app/credit_note.rs`
    - Read once, send the stored version, commit invoice and index in one block; a command returns only an id or an error
    - _Requirements: I3.1, I3.2, I5.1, I5.2, I8.2, I8.3, I8.4, I9.2, I15.1, I15.6_

- [x] 9. Digest, bundle and export
  - [x] 9.1 Write test `bundle_holds_every_revision_and_proof` in `tests/bundle.rs`
    - Build the journal in the fake Port with a small local Merkle helper checked against `skeleton/vectors/vectors.json` read as data
    - Write `apps/invoice-trail/verifier/fixtures/bundle.sample.json`
    - Also cover "not yet anchored", no other invoice's data, and `NoCoveringDigest`
    - _Requirements: I10.1, I10.2_
  - [x] 9.2 Implement `app/digest.rs`, `app/bundle.rs` and `app/export.rs`
    - `find_covering_digest` (query), `issue_covering_digest` (command), `build_bundle` (query over views), at most 8 proofs in flight
    - _Requirements: I10.1, I10.2, I15.1, I15.6_

- [x] 10. Seed
  - [x] 10.1 Write tests `seed_twice_writes_nothing_new` and a missing-ledger-id test in `tests/seed.rs`
    - Check at least one edit, one cancellation and one credit note, and the request counts of the design
    - _Requirements: I12.2, I12.3, I12.4, I15.6_
  - [x] 10.2 Implement `app/seed.rs` and `app/seed_data.rs`
    - Two phases, each one block with the index update; rerun reads the index once and writes nothing
    - _Requirements: I12.2, I12.3, I12.4_

- [x] 11. Ledger_Adapter
  - [x] 11.1 Write tests in `tests/http.rs` (feature `http`) against a local fake HTTP server: routes used, bearer on POST only, `table_exists` is success, `no_delete_op_sent`, token absent from every error
    - _Requirements: I5.3, I8.1, I13.4, I15.2_
  - [x] 11.2 Implement `adapters/wire.rs` and `adapters/http_port.rs`
    - `wire.rs` is the only file with API JSON shapes; 30 s timeout; percent-encoded segments; `version_conflict` maps to `Conflict`
    - _Requirements: I8.2, I8.3, I8.4, I13.4, I15.2_

- [x] 12. Binary wiring
  - [x] 12.1 Write tests `adapters_built_only_in_main` and `domain_has_no_io_or_async` in `tests/structure.rs`
    - _Requirements: I15.1, I15.3_
  - [x] 12.2 Implement `adapters/input.rs` and `main.rs`
    - Commands `business create`, `issue`, `edit`, `cancel`, `credit-note`, `export`, `seed`; read env, check config before building adapters, set exit codes
    - _Requirements: I12.1, I13.1, I13.3, I15.3_

- [x] 13. Offline verifier
  - [x] 13.1 Create the package `apps/invoice-trail/verifier` (`package.json`, `tsconfig.json`, `vitest.config.ts`) and write tests `bundle_verifies_offline`, `tampered_amount_fails`, `tampered_reason_fails`, `reordered_revisions_fail` and `no_float_in_verifier_money` in `tests/check.test.ts`, plus property test Property 8
    - **Property 8: Any tampering is detected by the verifier**
    - At least 256 runs, using `fixtures/bundle.sample.json`
    - **Validates: Requirements I11.2, I11.3, I11.4**
    - _Requirements: I6.6, I11.2, I11.3, I11.4, I11.6_
  - [x] 13.2 Implement `src/check.ts`
    - `verifyBundle` per design: leaf hash, ids, inclusion, ordering, coverage, `current` match; imports from `@kyrbeis/hash`
    - _Requirements: I11.2, I11.3, I11.4, I11.5_
  - [x] 13.3 Write tests `verify_html_is_up_to_date` and `verify_html_makes_no_network_request` in `tests/html.test.ts`
    - _Requirements: I11.1_
  - [x] 13.4 Implement `src/ui.ts`, `src/template.html` and `build.mjs`, and commit the built `verify.html`
    - One file, inlined hash code, CSP blocking network, anchor shown as reported with its Bitcoin block
    - _Requirements: I11.1, I11.5_

- [x] 14. Web data layer
  - [x] 14.1 Create the package `apps/invoice-trail/web` (`package.json`, `tsconfig.json`, `next.config.ts`, `vitest.config.ts`) and write tests in `tests/data.test.ts` with a fake fetch: GET only and no token, translation, `indexId` against `ids.json`, `formatInr` of 12345678 paisa as ₹1,23,456.78, plus property test Property 9
    - **Property 9: Indian formatting groups correctly**
    - At least 256 runs
    - **Validates: Requirements I14.4**
    - _Requirements: I9.3, I14.1, I14.4, I15.6_
  - [x] 14.2 Implement `src/lib/config.ts`, `client.ts`, `translate.ts`, `index-id.ts`, `inr.ts`, `diff.ts` and `bundle.ts`
    - Depend on `@kyrbeis/console-kit`; GET only; no token; `BigInt` and string math only
    - _Requirements: I9.3, I9.4, I14.1, I14.4, I10.1, I15.6_

- [x] 15. Web views
  - [x] 15.1 Write component tests for the business view and the CA view in loading, empty, error and filled states, plus `layout_fits_320px_both_themes`, in `apps/invoice-trail/web/tests/`
    - Fake fetch, no network; the CA view test asserts a fixed request count; the bundle route test asserts GET only
    - _Requirements: I9.3, I9.4, I14.2, I14.3, I14.5, I14.6, I14.7_
  - [x] 15.2 Implement `InvoiceList.tsx`, `layout.tsx`, `page.tsx` and `loading.tsx`
    - One request for the Index_Document; footer total as a `BigInt` sum
    - _Requirements: I9.3, I14.2, I14.4, I14.5, I14.6_
  - [x] 15.3 Implement `InvoiceDetail.tsx`, `RevisionBlock.tsx`, `LazyProof.tsx`, `src/app/invoices/[id]/page.tsx`, `src/app/api/proof/route.ts` and `src/app/api/bundle/[id]/route.ts`
    - Newest proof on load, older on click; Bundle download link
    - _Requirements: I9.4, I10.1, I14.3, I14.5_

- [~] 16. Stop point: report to the user before "Final checks"
  - Not done: no report was sent and the user has not replied. Do not start "Final checks" until then. The report holds the tasks done, the tests of each task with pass counts, anything that timed out without a result and any departure from the design.

- [~] 17. Final checks
  - Not done: waits for task 16 and the user's reply, and no results are recorded. Checks to run, once each: workspace nextest, clippy, fmt check, `pnpm -r test` and `pnpm -r typecheck`, a docker build of the API image; line counts with no file under `apps/invoice-trail/` over 280 lines; `git diff` empty on `skeleton/`, `apps/agent-witness` and `.kiro/agents` and showing only the edits of 1.2 on the shared files; a grep of the changed files for secret-looking values (keys, tokens, passwords, credentialed database URLs, email addresses, personal paths) finding none; the Reviewer agent run on all changes with its findings reported.
  - _Requirements: I6.6, I15.1, I15.2, I15.3, I15.4, I15.5, I15.7, I15.8, I15.9_

## Notes

- Every test is required; no sub-task is optional.
- Honest wording applies in code and docs: tampering is detected without the operator's help only once an anchor is confirmed; it is never prevented.
- Departures from the design are reported at the stop point.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3"] },
    { "id": 3, "tasks": ["2.1", "3.1"] },
    { "id": 4, "tasks": ["2.2", "3.2"] },
    { "id": 5, "tasks": ["4.1", "5.1"] },
    { "id": 6, "tasks": ["4.2", "5.2"] },
    { "id": 7, "tasks": ["6.1"] },
    { "id": 8, "tasks": ["6.2", "7.1"] },
    { "id": 9, "tasks": ["7.2"] },
    { "id": 10, "tasks": ["8.1"] },
    { "id": 11, "tasks": ["8.2"] },
    { "id": 12, "tasks": ["8.3"] },
    { "id": 13, "tasks": ["8.4"] },
    { "id": 14, "tasks": ["9.1", "10.1", "11.1"] },
    { "id": 15, "tasks": ["9.2", "10.2", "11.2"] },
    { "id": 16, "tasks": ["12.1"] },
    { "id": 17, "tasks": ["12.2", "13.1", "14.1"] },
    { "id": 18, "tasks": ["13.2", "13.3", "14.2"] },
    { "id": 19, "tasks": ["13.4", "15.1"] },
    { "id": 20, "tasks": ["15.2"] },
    { "id": 21, "tasks": ["15.3"] }
  ]
}
```
