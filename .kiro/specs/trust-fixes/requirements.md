# Requirements Document

## Introduction

Audits and the tamper-hunt run found small holes in trust code: a write guard that ignores case, paths and tokens that can leak, a lost write that answers 500, tampers that verification does not name, and duplicated checks that disagree. This feature closes each item test first. Each rule is stated once here; the design points to the ids and the tasks name them.

Kyrbeis detects tampering; it does not prevent it. Copy says "without being detected" and "once confirmed".

Out of scope: new product features, any change to the hashing rules or to an existing vector (new vectors and fixtures may be added), any other audit finding.

## Glossary

- **Trust_Fixes**: all changes of this spec.
- **Guard_Hook**: `.kiro/hooks/scripts/block_dangerous_writes.js`.
- **Local_Hook**: `.kiro/hooks/scripts/witness_local.js`.
- **Witness_Crate**: `apps/agent-witness/crates/witness`.
- **Invoices_Crate**: `apps/invoice-trail/crates/invoices`.
- **Redaction_Rule**: the rule in `adapters/redact_path.rs` that gives a path one Path_State.
- **Path_State**: one of `repo`, `no_file`, `outside_repo`, `redacted`.
- **Redaction_Fixture**: `apps/agent-witness/crates/witness/tests/fixtures/redaction_cases.json`.
- **Kit**: `@kyrbeis/console-kit` (`skeleton/packages/console-kit`).
- **Hash_Package**: `@kyrbeis/hash` (`skeleton/packages/hash`).
- **Verifier**: the offline bundle verifier in `apps/invoice-trail/verifier`, built into `verify.html` by `build.mjs`.
- **Composition_Root**: `compose.rs` for the API, `main.rs` for an app binary, the page files for an app's web pages.
- **Adapter_Crates**: `kyrbeis-pg`, `kyrbeis-ots`, `kyrbeis-btc-headers`, `kyrbeis-mirror`.
- **Db_Test**: a test that needs Postgres; run through `pnpm test:all`.
- **Tamper_Hunt**: `scripts/tamper-hunt` with its report `.kiro/workflows/tamper-hunt/last-run.md`.
- **Task_Report**: the written result of one item: test names, the first failing line, the passing run, any departure.
- **Failing_First_Run**: the first run of an item's named test, which must fail for the stated reason.

## Requirements

### W1: Test-first rule

**User Story:** As a maintainer, I want every fix proven by a test that failed first, so that no test is a test that cannot fail.

#### Acceptance Criteria

1. WHEN work starts on an item T1 to T14, THE Trust_Fixes SHALL, before changing any code, write the item's named test, run it once, confirm it fails for the reason stated for that item, and record the failing assertion line in the Task_Report.
2. WHEN the Failing_First_Run is recorded in the Task_Report, THE Trust_Fixes SHALL change the code and then run the same test once, which must pass.
3. IF the behaviour under test already works before the change, THEN THE Trust_Fixes SHALL make the Failing_First_Run a mutation: remove the check, confirm the test fails, then restore the file with `/bin/cp -f` or `git restore`, never `cp -i`.
4. THE Trust_Fixes SHALL NOT use a test that asserts a constant, skips an assertion, or mocks the expected answer.

### W2: Working rules

**User Story:** As a maintainer, I want the usual structure kept, so that the fixes do not add new debt.

#### Acceptance Criteria

1. THE Trust_Fixes SHALL keep the layering of `structure.md`: core code has no IO, services depend on ports, adapters depend inward.
2. THE Trust_Fixes SHALL keep exactly one Composition_Root per binary.
3. THE Trust_Fixes SHALL keep every file at most 280 lines.
4. THE Trust_Fixes SHALL write no secret in any file or fixture.
5. THE Trust_Fixes SHALL use plain words, no em dashes in UI text, and the exact terms of `language.md`.
6. THE Trust_Fixes SHALL leave the hashing rules and every existing vector unchanged.
7. IF an item needs an API shape change that breaks a client, THEN THE Trust_Fixes SHALL stop and tell the user before any design goes on.
8. THE Trust_Fixes SHALL change only the files an item needs, their tests, root `package.json`, `.github/workflows/ci.yml`, a new `audit.toml` and a new `.nvmrc`.

### W3: Test run rules

**User Story:** As a maintainer, I want runs that are cheap and leave nothing behind, so that the machine stays usable.

#### Acceptance Criteria

1. THE Trust_Fixes SHALL run each item's tests once with the narrowest target, plus the required Failing_First_Run.
2. THE Trust_Fixes SHALL run `pnpm test:all` only at the end of each task group.
3. IF a run returns nothing, THEN THE Trust_Fixes SHALL start it once in the background and read its log.
4. WHILE a run is in progress, THE Trust_Fixes SHALL NOT start a second copy of it.
5. WHEN a task ends, THE Trust_Fixes SHALL leave no background job or shell running.
6. THE Trust_Fixes SHALL NOT commit; the user handles commits.

### W4: Final checks

**User Story:** As a maintainer, I want one last gate, so that the whole change is checked together.

#### Acceptance Criteria

1. THE tasks SHALL group the items as: security (T1 to T3), bugs (T5 to T8, T14), structure (T9 to T11), pins and hygiene (T12, T13).
2. THE tasks SHALL end with one last task named "Final checks": `pnpm lint`, `pnpm test:all` with Docker, `pnpm test:hooks`, `pnpm test:scripts`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`, typecheck, the three builds, `cargo audit` clean with `audit.toml`, line counts, a secret grep, and the Reviewer agent.
3. THE run SHALL stop before "Final checks" with a report per item: test names, the failing line seen first, the passing run and any departure.

### T1: The write guard ignores case

**User Story:** As a maintainer, I want the guard to match names in any case, so that `.ENV` on a case-insensitive disk is blocked.

#### Acceptance Criteria

1. THE Guard_Hook SHALL match the file names `.env`, `.env.*` (except `.env.example`), `*.pem` and `*.key`, and the folder name `secrets/`, without regard to letter case.
2. WHEN a write targets any of `.ENV`, `.Env.Local`, `X.PEM`, `a.KEY` or `Secrets/x`, THE Guard_Hook SHALL exit with code 2.
3. WHEN a write targets `.ENV.EXAMPLE` or `.env.example`, THE Guard_Hook SHALL NOT exit with code 2 because of the `.env.*` pattern.

#### Required tests

- `dangerous_writes_block_any_case`: the five paths above; fails today. The same test also checks `.ENV.EXAMPLE` as a sixth path that must not block.

### T2: The Rust reader checks every path again

**User Story:** As a user of Agent Witness, I want no raw path published from the local journal, so that a bad hook line cannot leak a secret name.

#### Acceptance Criteria

1. WHEN the Witness_Crate reads a path string from the local journal, THE Witness_Crate SHALL evaluate it with the Redaction_Rule, relative to the repo root, before publishing it.
2. IF a path fails the Redaction_Rule, THEN THE Witness_Crate SHALL publish the Path_State `redacted` or `outside_repo` in its place and SHALL NOT publish any part of the raw path.
3. THE Redaction_Fixture SHALL be the single source of cases for both the Local_Hook test and the Witness_Crate test.
4. THE Redaction_Fixture SHALL include a case for each of the following: a symlink that points outside the repo, a backslash path, a file named `..foo` inside the repo (allowed), and an upper-case secret name.

#### Required tests

- `reader_rechecks_every_path`: a journal line holding a raw secret path is published as `redacted`.
- `hook_and_rust_agree_on_shared_cases`: the JS hook and the Rust rule give the same Path_State for every fixture case.

### T3: One token type per crate

**User Story:** As an operator, I want one secret type per crate that never prints, so that a log line cannot leak a token.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL define exactly one `Token` type, with the duplicate type deleted and no conversion between token types left in `main.rs`.
2. THE Witness_Crate SHALL define exactly one secret type.
3. THE `Debug` output and any formatting of each secret type SHALL NOT contain any part of the secret value.

#### Required tests

- `token_never_prints`: one in each crate; formats the value with `{:?}` and `{:#?}` and finds no part of it.

### T4: Business creation (done)

**User Story:** As a maintainer, I want this id kept, so that the audit list stays numbered.

#### Acceptance Criteria

1. THE id T4 SHALL stay unused: the work was done in spec `fix-business-create-ledger`, and its test now lives in the `e2e/` crate.

### T5: Invoice Trail opens on a year that has invoices

**User Story:** As a business owner, I want the home page to show the newest financial year that has invoices, so that I do not see an empty page.

#### Acceptance Criteria

1. WHEN the home page is opened without a `?fy=` query parameter, THE Invoice_Trail_Web SHALL show the newest financial year that has at least one index document.
2. THE Invoice_Trail_Web SHALL show a year switcher containing exactly one `?fy=YYYY` link for each financial year that has at least one index document, ordered newest first.
3. THE Invoice_Trail_Web SHALL mark the year currently shown in the year switcher.
4. THE financial-year rule SHALL be defined once in the shared lib `apps/invoice-trail/web/src/lib` and SHALL NOT be copied into the page.

#### Required tests

- `home_defaults_to_newest_fy_with_invoices`.
- `fy_switcher_lists_years_with_invoices`.

### T6: A losing concurrent write gets 409

**User Story:** As an API client, I want a stale write to be told to retry, so that a race is not an internal error.

#### Acceptance Criteria

1. IF a block commit finds that the expected block position no longer matches the ledger's current height, THEN `kyrbeis-pg` SHALL return `JournalError::VersionConflict` and commit no revisions from that block.
2. WHEN `JournalError::VersionConflict` is returned, THE API SHALL answer with HTTP status 409 and the error code `version_conflict`.

#### Required tests

- `concurrent_commit_loser_gets_409`: a Db_Test with two commits on the same expected version; fails today with 500.

### T7: Header disagreement is a typed error

**User Story:** As a verifier, I want disagreement between header sources matched by type, so that rewording an error cannot change a result.

#### Acceptance Criteria

1. WHEN the two header sources (mempool.space and blockstream.info) disagree, THE `kyrbeis-btc-headers` crate SHALL return a dedicated error variant for source disagreement, distinct from every other error variant, that survives to the caller.
2. WHEN the verification read path receives an error from `kyrbeis-btc-headers`, THE verification read path SHALL select its behaviour by matching the error variant and SHALL NOT read or compare the error's message text.
3. IF the verification read path receives the source-disagreement variant, THEN THE verification read path SHALL report the disagreement and SHALL NOT use either source's header as the confirmed result.

May need an `AppError` variant in `kyrbeis-ledger`; the user decides before design.

#### Required tests

- `header_disagreement_is_typed`: changing the error message text leaves the verification outcome unchanged.

### T8: Background job failures reach the logs

**User Story:** As an operator, I want a failing background job to show in the logs, so that I can see why anchoring stopped.

#### Acceptance Criteria

1. IF a background job returns an error or panics, THEN THE API SHALL write exactly one line to stderr with `eprintln!` that contains the job name and the error code, and contains no secret (no API key, token, password or database URL).
2. IF no code in the `kyrbeis-api` crate uses the `tracing` dependency, THEN THE `kyrbeis-api` crate SHALL NOT declare `tracing` in its dependencies.

#### Required tests

- `loop_failure_is_logged`: captures stderr of a failing job in a test binary run.

### T9: One revision-proof check

**User Story:** As a verifier, I want one check that a revision matches its proof, so that the console and the offline Verifier cannot disagree.

#### Acceptance Criteria

1. THE Hash_Package (or a small module beside it) SHALL hold the one check that a revision's leaf hash equals the hash of its content and that its inclusion path reaches the digest root.
2. THE Kit `ProofPath` and the Verifier SHALL both call that check and SHALL NOT contain a second implementation of it.
3. THE Verifier build SHALL inline that check into `verify.html`, so the Verifier works offline.
4. WHEN the same revision, path and digest root are given to both callers, THE shared check SHALL return the same result for hash letter case and for tree size rules (size zero, size one, and a leaf index at or beyond the tree size).

#### Required tests

- `revision_check_shared`: one test table run against both callers.
- `verify_html_is_up_to_date`: still passes.

### T10: InvoiceDetail only renders

**User Story:** As a maintainer, I want data loading out of the component, so that the component is a pure view.

#### Acceptance Criteria

1. THE InvoiceDetail data loader SHALL live in `apps/invoice-trail/web/src/lib` and SHALL fetch and assemble all data InvoiceDetail displays, using the same number of requests as before this change.
2. THE InvoiceDetail component SHALL render only the data passed to it as props and SHALL make zero network requests.

#### Required tests

- `invoice_detail_component_does_not_fetch`.

### T11: Adapters stop reading the environment

**User Story:** As a maintainer, I want only the Composition_Root to read the environment, so that adapters stay testable.

#### Acceptance Criteria

1. THE Adapter_Crates SHALL receive every connection string and setting as a constructor or function argument supplied by the Composition_Root.
2. THE Adapter_Crates SHALL NOT contain any reference to `std::env` in their source files, including `use` declarations and fully qualified paths such as `std::env::var`.

#### Required tests

- `adapters_read_no_env`: a source scan of the Adapter_Crates for `std::env`, with the Composition_Roots excluded.

### T12: Duplication pins

**User Story:** As a maintainer, I want duplicated values pinned by tests, so that a copy cannot drift.

#### Acceptance Criteria

1. THE Kit SHALL export one constant holding the cross-zone paths `/witness`, `/invoices` and `/witness/dba`, and all three apps SHALL import that constant instead of declaring the paths themselves.
2. WHEN the web `stable()` and the Verifier `stable()` receive the same input, THE two functions SHALL return byte-identical output.
3. THE file `skeleton/fixtures/money/paisa.json` SHALL be the single paisa fixture, and both the Rust money tests and the TypeScript `formatInr` tests SHALL read their cases from it.

#### Required tests

- `cross_zone_links_resolve`: renders each app's nav and checks every cross-app link resolves to a real route.
- `stable_matches_verifier_stable`.
- `paisa_fixture_shared`: one test in Rust and one in TypeScript.

### T13: Hygiene

**User Story:** As a maintainer, I want unused dependencies gone and builds repeatable, so that the supply chain is smaller and CI is stable.

#### Acceptance Criteria

1. THE Trust_Fixes SHALL remove `uuid` from the Witness_Crate manifest, and `@testing-library/react` and `jsdom` from the `site/web` manifest, and SHALL leave `cargo build --workspace --locked`, `cargo test --workspace --locked` and `pnpm -r test` passing.
2. IF no non-test source file of `kyrbeis-api` references `tower`, THEN THE Trust_Fixes SHALL remove `tower` from the `[dependencies]` table of `kyrbeis-api` and SHALL keep it under `[dev-dependencies]`.
3. THE `audit.toml` SHALL ignore the RUSTSEC entries for `libsqlite3-sys` and `rsa`, each with the reason "never built; in Cargo.lock only because of cargo issue 10801 with sqlx optional deps".
4. IF `cargo tree --target all` lists `libsqlite3-sys` or `rsa` as a built dependency, THEN THE Trust_Fixes SHALL NOT add that ignore entry to `audit.toml` and SHALL report the finding to the user.
5. THE CI workflow SHALL pass `--locked` to every `cargo` command in `ci.yml`.
6. THE repository SHALL pin Node 22 in `.nvmrc` (content `22`) and in the `engines.node` field of the root `package.json` (a range that accepts only major version 22).

#### Required tests

- `unused_deps_removed`: a script check that the named dependencies are absent from the manifests and that the builds still pass.
- `ci_uses_locked_and_node_pin`: a script check of `ci.yml`, `.nvmrc` and `engines`.

### T14: Every tamper is a named finding

**User Story:** As an auditor, I want every kind of tamper named at its seq, so that Verification never ends in a generic error.

#### Acceptance Criteria

1. IF a stored revision row cannot be decoded (for example a document id that is not a lowercase UUID), THEN THE verification read path SHALL report a tamper finding of kind `revision_undecodable` at that row's seq, and SHALL still check the roots.
2. WHEN Verification finds a well-formed revision that was inserted into the journal inside the range of a digest, THE Verification SHALL report a tamper finding of kind `revision_injected` at its seq and SHALL NOT report `revision_altered` for it.
3. WHEN a tamper finding carries an expected and an actual value, THE finding SHALL carry values that differ.
4. IF `expected_leaf` equals `actual_leaf`, or the expected root equals the actual root in a `digest_mismatch`, THEN THE Trust_Fixes SHALL either fix the finding so the values differ or record in the Task_Report why they are equal. A differing field may be added to the finding JSON only as an extra field, and only after `extra_finding_field_accepted` shows console-kit and the offline verifier accept it; if either rejects it, THE Trust_Fixes SHALL stop and tell the user.
5. WHEN the three required tests pass, THE Trust_Fixes SHALL rerun the Tamper_Hunt (stack up, seed, baseline, the five attacks, `last-run.md`) and SHALL require five of five attacks to pass.
6. IF an existing finding kind changes name or shape, THEN THE Trust_Fixes SHALL apply W2.7.

#### Required tests

- `undecodable_row_is_a_named_finding`: a Db_Test with a row inserted straight into Postgres.
- `injected_revision_is_reported_as_injected`: a Db_Test.
- `finding_fields_show_the_difference`: a Db_Test.
- `extra_finding_field_accepted`: console-kit and the offline verifier both accept a finding with an unknown extra field.
