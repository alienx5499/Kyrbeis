# Requirements Document

## Introduction

Audits found duplicated rules, use cases inside the HTTP crate, wire formats inside domains, and shared helpers copied between crates. This feature moves each one to its single owner, test first. It changes structure only: no new behaviour, no new route, no new hashing rule. Each rule is stated once here; the design points to the ids and the tasks name them.

Kyrbeis detects tampering; it does not prevent it. Copy says "without being detected" and "once confirmed".

Out of scope: anything the finished `trust-fixes` spec already did, any other audit finding. The ids S6 and S11 do not exist.

## Glossary

- **Structure_Cleanup**: all changes of this spec.
- **Hook_Scripts**: the files in `.kiro/hooks/scripts/`.
- **Redaction_Fixture**: `apps/agent-witness/crates/witness/tests/fixtures/redaction_cases.json`.
- **Kit**: `@kyrbeis/console-kit` (`skeleton/packages/console-kit`).
- **Api_Crate**: `kyrbeis-api`.
- **Invoices_Crate**: `apps/invoice-trail/crates/invoices`.
- **Witness_Crate**: `apps/agent-witness/crates/witness`.
- **Invoice_Web**: `apps/invoice-trail/web`.
- **Witness_Web**: `apps/agent-witness/web`.
- **Verifier**: the offline bundle verifier in `apps/invoice-trail/verifier`.
- **Read_Bounded**: the bounded body reader copied in `kyrbeis-ots`, `kyrbeis-mirror` and `kyrbeis-btc-headers`.
- **Structure_Test**: a test that scans source files for a forbidden or required pattern.
- **Db_Test**: a test that needs Postgres; run through `pnpm test:all`.
- **Task_Report**: the written result of one item: test names, the first failing line, the passing run, any departure.
- **Failing_First_Run**: the first run of an item's named test, which must fail for the stated reason.

## Requirements

### C: Constraints

**User Story:** As a maintainer, I want one set of limits for every item, so that a cleanup cannot change what the product does.

#### Acceptance Criteria

1. THE Structure_Cleanup SHALL change only the files an item needs, their tests, `.kiro/steering/structure.md` (S13 only), `Cargo.toml` files (S12 `hex` only), one new migration (S4 only) and spec task checkboxes.
2. THE Structure_Cleanup SHALL leave the hashing rules and every existing vector unchanged; new vectors and fixtures are allowed.
3. THE Structure_Cleanup SHALL leave every HTTP route, request shape and reply shape unchanged.
4. IF an item needs a route, request or reply change, THEN THE Structure_Cleanup SHALL stop and tell the user before any design goes on.
5. THE Structure_Cleanup SHALL add no runtime dependency except `hex` in the crates named in S12.
6. THE Structure_Cleanup SHALL keep each app copyable out of the repository: an app crate SHALL NOT depend on a skeleton crate.
7. THE Structure_Cleanup SHALL keep the layering of `structure.md`, one composition root per binary, every file at most 280 lines, no secret in any file or fixture, and no em dash in UI text.
8. THE Structure_Cleanup SHALL add no O(n^2) loop and SHALL NOT read a whole table to answer a per-row question.
9. THE Structure_Cleanup SHALL use the exact terms of `language.md`.

### W1: Test-first rule

**User Story:** As a maintainer, I want every item proven by a test that failed first, so that no test is a test that cannot fail.

#### Acceptance Criteria

1. WHEN work starts on an item, THE Structure_Cleanup SHALL write the item's named tests, run them once, confirm they fail for the stated reason, and record the failing line in the Task_Report before changing any code.
2. WHEN the Failing_First_Run is recorded, THE Structure_Cleanup SHALL change the code and then run the same tests once, which must pass.
3. WHERE an item is a pure move, THE Failing_First_Run SHALL be either the new Structure_Test failing on the old layout, or a mutation: remove the check, confirm the failure, then restore the file with `/bin/cp -f` or `git restore`.
4. THE Structure_Cleanup SHALL NOT use a test that asserts a constant, skips an assertion, or mocks the expected answer.

### W2: Test run rules

**User Story:** As a maintainer, I want cheap runs that leave nothing behind, so that the machine stays usable.

#### Acceptance Criteria

1. THE Structure_Cleanup SHALL run each task's tests once with the narrowest target.
2. THE Structure_Cleanup SHALL run `pnpm test:all` only at the end of each task group.
3. WHILE a run is in progress, THE Structure_Cleanup SHALL NOT start a second copy of it.
4. WHEN a task ends, THE Structure_Cleanup SHALL leave no background job running.
5. THE Structure_Cleanup SHALL NOT commit; the user handles commits.

### S1: One secret-name rule for hooks

**User Story:** As a maintainer, I want one list of secret file names in the hooks, so that two copies cannot drift.

#### Acceptance Criteria

1. THE file `.kiro/hooks/scripts/secret_names.js` SHALL export `isSecretName(base)`, which matches `.env`, `.env.*`, `*.pem`, `*.key` and `secrets/` without regard to letter case, and does not match `.env.example`.
2. THE `block_dangerous_writes.js` and `witness_local.js` scripts SHALL both require `secret_names.js`, and no other Hook_Scripts file SHALL contain the pattern list.
3. THE Rust Redaction_Rule SHALL keep its own copy, checked against the Redaction_Fixture.

#### Required tests

- `hooks_share_one_secret_rule`: a Structure_Test; the pattern list appears once in Hook_Scripts.
- `secret_name_table`: every Redaction_Fixture row that names a secret runs through `isSecretName`.

### S2: Ledger reads are one trait

**User Story:** As a maintainer, I want each handler to depend on the narrow trait it uses, so that the sandbox and the ledger cannot answer a read differently.

#### Acceptance Criteria

1. THE Api_Crate SHALL define the trait `LedgerReads` with `get_document`, `get_history`, `list_digests`, `prove_inclusion` and `prove_consistency`, and `Backend` and `SandboxPart` SHALL both extend it.
2. THE Api_Crate SHALL implement `LedgerReads` through one macro `impl_ledger_reads!` used by both implementation macros.
3. THE Api_Crate SHALL split the rest of `Backend` into `LedgerWrites`, `Verify`, `LoopPasses` and `SandboxOps`, and keep `Backend` as a blanket supertrait of them.
4. WHEN a handler is compiled, THE handler SHALL take only the trait it uses.

#### Required tests

- `sandbox_and_backend_share_reads`: one validation case run through both.
- `handlers_take_narrow_traits`: a Structure_Test of trait bounds in `routes/`.
- The whole Api_Crate suite stays green.

### S3: Use cases leave the HTTP crate

**User Story:** As a maintainer, I want business rules in the application layer, so that the HTTP crate only translates.

#### Acceptance Criteria

1. THE function `kyrbeis-ledger::app::queries::get_head(journal, digests, ledger, table, doc, digest)` SHALL hold the rule that a head revision has `seq <= tip_seq`, now in `routes/head.rs`.
2. THE function `kyrbeis-ledger::app::commands::digest_if_behind` SHALL hold the rule now in `loops/digest.rs`.
3. THE ledger or anchoring application layer SHALL hold the rule that an unknown ledger is an error and not an empty list, and the filter that an anchor belongs to the asked ledger, both now in `backend_macro.rs`.
4. THE route handler and the loop SHALL only call these functions.

#### Required tests

Each runs in the owning crate with in-memory stores.

- `get_head_respects_tip_seq`
- `digest_if_behind_skips_when_current`
- `unknown_ledger_is_not_empty`
- `foreign_anchor_filtered`

### S4: History reads one document

**User Story:** As an API client, I want a document's history read from that document's rows only, so that one history does not read the whole journal.

#### Acceptance Criteria

1. THE `JournalStore` port SHALL have `document_revisions(ledger, table, doc)`, implemented in memory and in `kyrbeis-pg`.
2. THE `kyrbeis-pg` implementation SHALL use an indexed query, with the index added in one new migration only if it is missing.
3. THE `get_history` query SHALL call `document_revisions` and SHALL NOT read the whole journal.

#### Required tests

- `get_history_reads_only_the_document`: a counting fake; rows read equal the document's revisions.
- `document_revisions_matches_full_scan`: a Db_Test.

### S5: Anchoring has its own errors

**User Story:** As a maintainer, I want anchoring faults typed, so that no anchor conflict is told as a journal conflict and no fault is a string.

#### Acceptance Criteria

1. THE anchoring ports SHALL return an `AnchoringError` enum in which an anchor-store conflict is its own variant, and the Api_Crate SHALL convert it with one `From` at the edge.
2. THE upgrade step SHALL use `enum UpgradeFault { Parse, Verify, Domain(AnchorError), Calendar }` in place of `String` in `Answer::Failed`, in confirm and in `TickReport.errors`.
3. IF a receipt length overflows, THEN THE receipt code at `receipts.rs:46` SHALL return an `AnchorError` and SHALL NOT call `expect`.
4. THE HTTP status codes and messages SHALL stay unchanged.

#### Required tests

- `anchor_conflict_is_typed`
- `upgrade_fault_is_typed`
- `receipt_length_overflow_is_error`
- The existing error-mapping tests pass unchanged.

### S7: Invoice document layout leaves the domain

**User Story:** As a maintainer, I want the domain free of the JSON layout, so that the layout is an adapter detail.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL move `domain/json.rs` to `app/document.rs` (or `adapters/document.rs`, as `structure.md` places it).
2. THE Invoices_Crate `domain/index.rs` SHALL NOT build `serde_json` values.
3. THE Invoices_Crate SHALL rename the bundle types `BundleInclusion`, `BundleRevision` and `BundleDigest`.
4. THE document bytes SHALL stay identical.

#### Required tests

- `invoice_domain_has_no_serde_json`: a Structure_Test.
- `document_bytes_unchanged`: a golden fixture written before the move, from the current code.

### S8: One proof-bundle contract

**User Story:** As an accountant, I want the Rust export and the web route to give the same proof bundle, so that the Verifier accepts either.

#### Acceptance Criteria

1. THE Rust export (`app/bundle.rs`, `export.rs`, `digest.rs`) and the Invoice_Web route (`lib/bundle.ts`, `lib/covering.ts`) SHALL produce byte-identical bundle JSON for the same history.
2. THE Rust test SHALL write the bundle for a fixed history to `apps/invoice-trail/verifier/fixtures/bundle_golden.json`, and the web test SHALL build the bundle from the same history and compare bytes.
3. IF the two outputs differ, THEN THE Task_Report SHALL record the first differing field, and THE Structure_Cleanup SHALL fix the side that breaks the verification spec.

#### Required tests

- `rust_and_web_bundles_identical`

### S9: Witness domain does not know the hook wire format

**User Story:** As a maintainer, I want the domain free of hook field names, so that a hook change touches one adapter.

#### Acceptance Criteria

1. THE Witness_Crate SHALL move JSONL parsing, including field names such as `input_sha256` and `output_sha256`, to `adapters/line_json.rs`.
2. THE Witness_Crate domain SHALL keep `Line` and the path re-check from `trust-fixes`.

#### Required tests

- `witness_domain_has_no_wire_names`: a Structure_Test.

### S10: Web components only render

**User Story:** As a maintainer, I want fetching and picking logic out of components, so that each has one home.

#### Acceptance Criteria

1. THE Invoice_Web fetch adapter now in `LazyProof.tsx` SHALL move to `web/src/lib/webFetch.ts`, as in Witness_Web.
2. THE status badge SHALL have one `Status` export, used by `InvoiceList` and `InvoiceDetail`.
3. THE function `smallestCovering` SHALL move into the Kit file `lib/digestPick.ts` beside `defaultDigest`, with one return type, and both apps SHALL import it from there.

#### Required tests

- `components_define_no_fetch`: a Structure_Test of `components/`.
- `status_badge_single_source`
- `smallest_covering_table`: in the Kit.

### S12: Shared helpers

**User Story:** As a maintainer, I want one copy of each helper where apps allow it, so that fixes land once.

#### Acceptance Criteria

1. THE function `rfc3339_from_epoch` SHALL move into `kyrbeis-anchoring::domain::time` beside `parse_utc`, and the Api_Crate SHALL use it.
2. THE Witness_Crate SHALL keep its own copy of `rfc3339_from_epoch`, pinned by `known_instants`.
3. THE Api_Crate, `kyrbeis-ots` and `kyrbeis-mirror` SHALL encode hex with `hex::encode`.
4. THE strict lowercase hex decoders SHALL stay hand-written, because `hex::decode` accepts upper case.
5. THE TypeScript `safeFromHex` SHALL be `try { return fromHex(v) } catch { return null }`.

#### Required tests

- `rfc3339_round_trip`: a property test of at least 256 cases; proves `rfc3339_from_epoch` and `parse_utc` are inverses.
- `hex_encode_matches_vectors`: one in each of the three crates.
- `strict_decoder_rejects_upper_case` still passes.

### S13: Pins and notes

**User Story:** As a maintainer, I want the remaining copies pinned and the rule noted, so that drift fails a test.

#### Acceptance Criteria

1. THE three Read_Bounded copies SHALL each pass the same stub test: content-length absent, body over the limit, request rejected.
2. THE test `assert_helper_matches_vectors` SHALL also run the Invoices_Crate test fake `jcs()` over the `leaf_tests` preimages of `vectors.json` and compare the result with `canonical`.
3. THE sandbox crate SHALL run the same `layering.rs` checks as the ledger crate.
4. THE file `structure.md` SHALL say in one plain line that loop and replay commands may return ids or counts.

#### Required tests

- `oversize_body_without_length_rejected`: one in each of the three crates.
- `fake_jcs_matches_leaf_tests`
- The sandbox layering tests.
