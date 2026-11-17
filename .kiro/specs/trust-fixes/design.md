# Design Document

## Overview

This design points to the ids in `requirements.md` (W1 to W4, T1 to T14) and does not restate their rules. Each item below lists the files touched, the approach and the test location. File names and current behaviour were read from the source on the day this was written. Every item follows W1: write the named test, see it fail, then change the code.

Three points needed the user's answer (W2.7). The answers D1 to D3 are recorded under "Decisions":

- D1: typed variants and a new store method in `kyrbeis-ledger` (T7, and the read path of T14).
- D2: a new finding kind in the verification JSON, and an additive field (T14).
- D3: the Path_State for a symlink that leaves the repo (T2).

## Architecture

No new layer and no new composition root (W2.1, W2.2). Where an item needs a new dependency edge it runs inward:

- T2 adds a small port (`PathCheck`) in the Witness_Crate application layer. Its adapter wraps `redact_path`. `main.rs` builds it.
- T3 makes the Witness_Crate adapter use the secret type of the application layer, not the other way round.
- T11 moves every `std::env` read out of the Adapter_Crates and into `compose.rs` and the test helpers.
- T14 adds a read method `revisions_lenient` to the `JournalStore` port with no default body. The Postgres and the memory store both implement it (D1).

```mermaid
flowchart LR
  Hook[witness_local.js] --> Journal[local journal]
  Journal --> Src[FileSource] --> Replay[replay app]
  Replay --> PC[PathCheck port] --> RP[redact_path adapter]
  Replay --> Port[Port] --> Http[HttpPort]
```

## Components and Interfaces

### W1 to W4: process items

No product code. W1 and W3 are rules for how the tasks run; the task list repeats them as a checklist per item. W4.1 gives the task order: security (T1 to T3), bugs (T5 to T8, T14), structure (T9 to T11), pins and hygiene (T12, T13), then "Final checks". T4 stays unused.

### T1: The write guard ignores case

- Files: `.kiro/hooks/scripts/block_dangerous_writes.js`.
- Now: `checkPath` tests `base.startsWith(".env")`, `base.endsWith(".pem")`, `base.endsWith(".key")` and `parts.includes("secrets")` on the original text, so `.ENV` passes.
- Approach: compare `base` and `parts` in lower case for rules 1 to 3. Keep `shown` built from the original relative path. Rules 4 and 5 stay as they are (T1 does not name them).
- Test: new `.kiro/hooks/scripts/tests/block_dangerous_writes.test.js`, `dangerous_writes_block_any_case`, using `helpers.js`. The older checks in `self_test.js` (lines 69 to 92) stay.

### T2: The Rust reader checks every path again

- Files:
  - `apps/agent-witness/crates/witness/src/app/port.rs`: new trait `PathCheck { fn check(&self, raw: &str) -> PathField }`.
  - `src/adapters/repo_paths.rs` (new, one function body): implements `PathCheck` by calling `redact_path(raw, &root)`; declared in `adapters.rs`.
  - `src/app/replay.rs`: `replay` takes `&impl PathCheck`. After `Line::parse`, a `Repo(p)` path is replaced with `check.check(&p)` before the `ActionRecord` is built.
  - `src/main.rs`: builds the adapter with the current directory as repo root.
  - `.kiro/hooks/scripts/witness_local.js`: see below.
  - `tests/fixtures/redaction_cases.json`: new cases.
- Now: `domain/line.rs` `path_of` keeps every string except `[redacted]` as `PathField::Repo(s)`. `redact_path` is used only by tests, never on the replay path. A hand-written journal line with a raw secret or absolute path is published as it is.
- Why a port: `redact_path` reads the disk (`canonicalize`), so it cannot live in the domain or the application layer. The raw journal text is not rewritten, because `action_uuid(l.0.as_bytes())` and `line_id` hash it and replay must stay idempotent.
- Hook differences found against `redact_path`, each settled by the fixture:
  - `witness_local.js` `resolvePath` treats any `rel` that starts with `..` as outside, so a file `..foo` inside the repo is wrongly outside. Use `rel === ".."` or a `..` plus separator prefix.
  - A backslash path is `Redacted` in Rust. The hook splits on both separators but does not redact it. Add the same rule.
  - A symlink that leaves the repo is `[redacted]` in the hook and `OutsideRepo` in Rust. D3: both give `outside_repo`; the hook and its test change. Symlinks are resolved with `lstat`/`realpath` only; the target file is never read.
- Fixture: add four cases (symlink out of the repo, backslash path, `..foo` inside the repo as `Repo`, an upper-case `.ENV` as `Redacted`). Cases keep `raw` and `expected`; the symlink case adds `"setup": "symlink_outside"` and each harness creates the link in its temporary repo. Fake names only.
- Tests:
  - `reader_rechecks_every_path`: `tests/replay.rs` (existing module of `tests/main.rs`), using the fake port from `tests/support/`.
  - `hook_and_rust_agree_on_shared_cases`: the JS side extends the existing `hook_matches_redact_path_on_shared_cases` in `.kiro/hooks/scripts/tests/witness_local.test.js`; the Rust side extends `tests/redact_path.rs`, which already reads the fixture with `include_str!`.
- Existing tests that change: callers of `replay` in `tests/replay.rs` and `tests/support/`; `hook_symlink_outside_repo_redacted` (D3: now expects `outside_repo`).

### T3: One token type per crate

- Invoices_Crate: there are two identical `Token` types, `src/adapters/token.rs` and `src/app/token.rs`. `main.rs` re-wraps the config token (`Token::new(c.token.expose())`).
  - Delete `adapters/token.rs` and its `pub mod token;` in `adapters.rs`. `adapters/http_port.rs` imports `crate::app::token::Token`. `main.rs` drops the adapter import and passes `Some(c.token)`.
- Witness_Crate: `src/app/config.rs` has `Secret` and `src/adapters/token.rs` has `Token`; `main.rs` `port()` converts one into the other.
  - Keep `Secret` (application layer). Add `Secret::new(String)`. Delete `adapters/token.rs`. `HttpPort::new` takes `Secret`; `main.rs` passes `cfg.token.clone()`.
  - The unit test in `adapters/token.rs` moves to `config.rs`; the `HttpPort` unit test `debug_hides_token` uses `Secret::new`.
- Tests: `token_never_prints` as a module of `tests/main.rs` in each crate. It formats the secret, `Config` and `HttpPort` with `{:?}` and `{:#?}` and looks for the value. The value is an obviously fake string.

### T5: Invoice Trail opens on a year that has invoices

- Files: new `apps/invoice-trail/web/src/lib/fy.ts`; new `src/components/FySwitch.tsx`; `src/app/page.tsx` (page file, the composition root of the web app).
- Now: `page.tsx` holds `defaultFy` and `parseFy` and always opens on the calendar-derived year, so a ledger seeded in an earlier year opens empty. The only way to see another year is to type `?fy=`.
- Approach: `fy.ts` owns the whole rule: `currentFy(today)`, `parseFy(raw)` (returns `null` if absent or malformed), and `yearsWithInvoices(client, ledgerId, today)`. The last one asks `loadInvoiceRows` (one `document()` GET per candidate year) for the current financial year and the four before it, newest first, and keeps those with at least one row. Without `?fy=` the page shows the first of them, or the current year when none exist. `FySwitch` renders one `?fy=YYYY` link per year, marks the shown one with `aria-current="page"`, and is given the list by the page.
- Decided: the window is five financial years. The probes run in parallel and count toward the existing request cap; the existing cap test must still pass. A `?fy=` outside the window still opens; it is not listed.
- Tests: new `apps/invoice-trail/web/tests/fy_home.test.tsx` with `home_defaults_to_newest_fy_with_invoices` and `fy_switcher_lists_years_with_invoices`, using the fake client in `tests/helpers.ts`.

### T6: A losing concurrent write gets 409

- Files: `skeleton/crates/kyrbeis-pg/src/block.rs`.
- Now: `commit_block` loads the tip with no lock, then `append_block` takes the advisory lock and compares `first_seq` and `height` with the stored next values. A loser fails that check with `AppError::Store("stale block position")`, which `http/error.rs` maps to 500 `internal`.
- Approach: in that branch return `AppError::Journal(JournalError::VersionConflict)`. Nothing is inserted at that point, so the transaction rolls back unchanged (T6.1). `http/error.rs` already maps `VersionConflict` to 409 `version_conflict`, so T6.2 needs no API code.
- Shape check (W2.7): no change. The status and code `409 version_conflict` already exist in `errors.rs` tests. A client that retried on 409 now also retries on this race, which is the intent.
- Tests: `concurrent_commit_loser_gets_409` as a Db_Test in `skeleton/crates/kyrbeis-api/tests/pg_flow.rs` (HTTP level, two commits on one expected position). Existing test that changes: `kyrbeis-pg/tests/append_block.rs` `stale()` now expects `VersionConflict`.

### T7: Header disagreement is a typed error

- Files: `kyrbeis-ledger/src/app/error.rs` (D1), `kyrbeis-btc-headers/src/error.rs`, `kyrbeis-verification/src/app/collect.rs`, `kyrbeis-api/src/http/error.rs`.
- Now: `HeaderError` becomes `AppError::Store(text)`. `collect.rs` `outcome` matches `t == "header disagreement"` and `t.starts_with("header ")`, with two constants that a test keeps in step with `HeaderError::text`.
- Smallest change: two unit variants in `AppError`, `HeaderDisagreement` and `HeaderUnavailable`.
  - `From<HeaderError> for AppError` maps `Disagreement` to the first and every other header failure to the second. `Store` is no longer used for headers.
  - `collect.rs` `outcome` matches the variants. The two constants and the test `constants_match_header_error_text` are deleted.
  - `AppError` `Display` gets two arms. `http/error.rs` is an exhaustive match on `AppError`, so it gets one arm giving `Self::internal()`, the same answer a header `Store` error gives today.
  - Two variants are needed because T7.2 forbids reading text for the "other header failure" case too. A single `Header(HeaderFault)` variant would be the same size and nests one more type; the unit pair is the smaller edit.
- Shape check (W2.7): no API change. A header error never reaches a client as itself: in the read path it becomes `HeadersDisagree` or `HeadersUnavailable` in the report, and anywhere else it is 500 `internal`. `AppError` is a Rust type inside the workspace; only the exhaustive match above needs an arm. No other crate matches it exhaustively (searched).
- Tests: `header_disagreement_is_typed` in `kyrbeis-verification/tests/app_headers.rs`: a header port that returns the disagreement variant, checked with two different `Display` texts. Existing tests that change: `kyrbeis-btc-headers/tests/dual_fake.rs` (line 69) and `dual_stub.rs`, which compare against `Store("header disagreement")`.

### T8: Background job failures reach the logs

- Files: `kyrbeis-api/src/loops/runner.rs`, `kyrbeis-api/Cargo.toml`.
- Now: `step` calls `tracing::warn!`. No subscriber is installed anywhere in the crate (`main.rs` uses only `eprintln!`), so the line is dropped. `step` also has no job name.
- Approach: `step` and `run` take a `name: &'static str` ("digest", "anchor", "purge"; the mirror sync runs inside the anchor tick). The error branch writes `eprintln!("kyrbeis-api: loop {name} failed: {code}")` with `code` from `ApiError::from(e).code`; the panic branch writes `... panicked`. Both strings are fixed words, so no secret can enter.
- `tracing` leaves `[dependencies]` (T8.2) and moves to `[dev-dependencies]`, because `tests/tracing_secrets.rs` uses the crate directly. That test stays; its capture now sees nothing from `src/`, which is the point.
- Tests: new `tests/loop_log.rs` module in `tests/main.rs`, `loop_failure_is_logged`. It re-runs its own test binary with an environment flag and reads stderr, the way `tracing_secrets.rs` already uses `Command`. Existing calls of `step` in `tests/loops.rs` and `tests/props_loops.rs` gain the name argument.

### T9: One revision-proof check

- Files: new `skeleton/packages/hash/src/revision.ts`, `index.ts` (export), `console-kit/src/components/ProofPath.tsx`, `apps/invoice-trail/verifier/src/revision.ts`, regenerated `verify.html`.
- Now: two checks that differ.
  - `ProofPath.check` compares the content leaf with `toLowerCase()`, needs `tree_size > seq`, and `findMismatch` needs the proof and digest tree sizes equal.
  - `revisionReason` compares `toHex(leaf) !== rev.leaf_hash` (case sensitive), needs `seq <= digest.tip_seq`, and `proof.tree_size === digest.tree_size`.
- Approach: `verifyRevision({ canonical, leaf_hash, seq }, inclusion, digest)` in the Hash_Package, returning `null` or a failed part (`"leaf" | "path" | "root"`). One rule set: hex compared in lower case; `tree_size` of proof and digest equal; `seq < tree_size` (so size 0 and size 1 behave as `verifyInclusion` already does); `leaf_index === seq`. Both callers keep their own wording and map the part to it. `ProofPath` keeps `findMismatch` only for the "path node" blame it names before hashing, calling the shared check for the rest.
- `build.mjs` already bundles `@kyrbeis/hash` through an alias to its source, so the shared code lands in `verify.html` with no build change (T9.3). Run the build to refresh `verify.html`.
- Tests: `revision_check_shared`: one table in `skeleton/packages/hash/tests/revision-check.test.ts`, also imported by `console-kit/tests/proof-path.test.tsx` and `verifier/tests/check.test.ts` so both callers run every row. `verify_html_is_up_to_date` (`verifier/tests/html.test.ts`) stays. The hashing rules and `vectors.json` are not touched (W2.6).

### T10: InvoiceDetail only renders

- Files: new `apps/invoice-trail/web/src/lib/invoiceDetail.ts`, `src/components/InvoiceDetail.tsx`, `src/app/invoices/[id]/page.tsx`.
- Now: `InvoiceDetail` is an async component that makes the five GETs (history, digests, newest proof, anchor, head) and catches `ApiError`.
- Approach: `loadInvoiceDetail(client, ledgerId, id)` moves that code unchanged (same requests, same order) and returns `{ view, history, digest, proof, anchor, head }` or `{ error }`. The page calls it and passes the result as props. `InvoiceDetail` becomes a plain function of `props.detail`; the `unknown_document` empty state and the error view render from the `error` field.
- Tests: `invoice_detail_component_does_not_fetch` in `tests/invoice_detail.test.tsx`: render with a fetch that fails the test if called. Existing tests in that file and in `iso_shown_as_readable_time_element.test.tsx` call the loader first and then the component.

### T11: Adapters stop reading the environment

- Files: `kyrbeis-mirror/src/git_config.rs` (`from_env`, lines 22 to 25: no caller in the workspace; delete it), `kyrbeis-pg/src/lib.rs` (`connect`), `kyrbeis-pg/src/sandbox/mod.rs` (`connect_sandbox_schema`), `kyrbeis-api/src/compose.rs`. `kyrbeis-ots` and `kyrbeis-btc-headers` have no `std::env` in `src/`.
- Approach: `connect(url: &str)` and `connect_sandbox_schema(url: &str)`. `compose.rs` passes the database URL from its `Config` (it already holds it and today only checks that it exists). A shared test helper in each test tree reads `DATABASE_URL` and calls the new functions. Callers: `kyrbeis-pg/tests/common/mod.rs`, `journal_store.rs`, `sandbox_registry.rs`; `kyrbeis-verification/tests/support/pg.rs`; `kyrbeis-api/tests/pg_flow.rs`, `sandbox.rs`, `sandbox/limits.rs`, `support/sandbox_rig.rs`.
- Test: `adapters_read_no_env`: a source scan of `src/` in the four Adapter_Crates for `std::env`, placed in the `e2e` crate tests (confirm the file layout when the task starts). It scans `src/` only; tests may read the environment.

### T12: Duplication pins

- Cross-zone paths: new `skeleton/packages/console-kit/src/zones.ts` with one `ZONE_PATHS` constant (`witness`, `invoices`, `dba`), exported from `index.ts`. The three navs import it: `apps/agent-witness/web/src/lib/nav.ts`, `apps/invoice-trail/web/src/lib/nav.ts`, `site/web/src/lib/nav.ts`. Test `cross_zone_links_resolve`: one test per app that renders its nav and checks each cross-app href against the other apps' route tables (`agent-witness/web/src/lib/routes.ts` and the page directories).
- `stable()`: the web copy is `apps/invoice-trail/web/src/lib/stable.ts`; the verifier copy is private in `verifier/src/check.ts`. Export the verifier one. Test `stable_matches_verifier_stable` in `verifier/tests/check_pins.test.ts`: a fast-check property (256 cases) with random JSON values, comparing both outputs.
- Paisa fixture: new `skeleton/fixtures/money/paisa.json`, a list of `{ "paisa": "-12345678", "rupees": "-123456.78", "inr": "-₹1,23,456.78" }`. Rust `tests/money.rs` checks `to_rupees_string` against `rupees` (and `parse_rupees` back to `paisa`). TypeScript `tests/inr.test.ts` checks `formatInr(paisa)` against `inr`. Test `paisa_fixture_shared` is one test on each side. Existing literal cases move into the fixture. The two sides differ in output shape (plain rupees against grouped rupees), which is why the fixture carries both.

### T13: Hygiene

- `apps/agent-witness/crates/witness/Cargo.toml`: remove `uuid` (nothing in `src/` or `tests/` uses it; the ids are built by hand in `domain/ids.rs`). `site/web/package.json`: remove `@testing-library/react` and `jsdom` (no file under `src/` or `tests/` references them; confirm there is no vitest `environment` setting when the task runs). `kyrbeis-api/Cargo.toml`: remove `tower` from `[dependencies]` (only `tower_http` is used in `src/`); `[dev-dependencies]` already has it with the `util` feature.
- New `audit.toml` at the root with the two ignores. The advisory ids are read from `cargo audit` when the task runs, then written with the reason as a comment. Before writing, run `cargo tree --target all -i libsqlite3-sys` and the same for `rsa`; if either is built, stop and report (T13.4).
- `.github/workflows/ci.yml`: add `--locked` to `cargo clippy` and `cargo nextest run`. `cargo fmt` does not take `--locked`, so the check exempts `fmt`. This reads T13.5 as "every cargo command that accepts the flag"; say so in the Task_Report.
- New `.nvmrc` containing `22`; root `package.json` gets `"engines": { "node": ">=22 <23" }`. CI already uses `node-version: 22`.
- Tests: new `scripts/trust-fixes-hygiene.test.mjs` (run by `pnpm test:scripts`) with `unused_deps_removed` and `ci_uses_locked_and_node_pin`. The first reads the manifests; the build part is the existing `cargo build --workspace --locked` and `pnpm -r test` in the final checks.

### T14: Every tamper is a named finding

- Files: `kyrbeis-ledger/src/app/ports.rs` (method without default, D1), the memory store in `kyrbeis-ledger`, `kyrbeis-pg/src/journal.rs` and `rows.rs`, `kyrbeis-verification/src/app/{ports,readonly,collect}.rs`, `src/domain/{finding,inputs,revisions,digests,report}.rs`, `kyrbeis-api/src/json/report.rs`, `console-kit/src/api-types.ts` and `components/findings.ts`.
- Read path (T14.1). Now `journal.rs` `records()` turns the first bad row into `AppError::Store("bad stored row")`, the whole read fails and verification ends in an internal error.
  - Add to the `JournalStore` port a method `revisions_lenient(id, range) -> (Vec<RevisionRecord>, Vec<RevisionSeq>)` with no default body, so no store can skip it. `PgJournalStore` implements it: rows that decode go to the first list, rows that do not go to the second as their column `seq`. The memory store implements it too; it holds typed records, so its second list is empty. A unit test per store calls it. `ReadJournal` calls it; `JournalRead::revisions` and `VerificationInputs` carry the second list as `undecodable`.
  - `check_revisions` emits `TamperFinding::RevisionUndecodable { seq }` for each, and treats those seqs as present so no `revision_missing` is added for them. `report.rs` gives it a new sort key (8) so no existing key moves. Roots are still checked on the rows that decode; a digest that covers an undecodable seq reports `digest_mismatch`, which is correct because that revision cannot be confirmed.
  - `FindingJson` gets `RevisionUndecodable { seq }`, snake case `revision_undecodable` (D2).
- Injected, not altered (T14.2). Today `revision_injected` comes from two places: two rows claiming one seq (`revisions.rs` `injected`) and a digest that fails with no revision finding in its range (`digests.rs` `localise`). The hunt's last run shows `revision_altered` at seq 6 for a row past the newest digest (six rows, seq 0 to 5). `injected_revision_is_reported_as_injected` (D2) inserts a well-formed row inside a digest's range, with later rows renumbered, and expects `revision_injected` at that seq and no `revision_altered` at it.
  - A well-formed row past the newest digest cannot be told from a normal later write, so it stays unnamed. Only the write path detects it, not verify. One line says so in `.kiro/workflows/tamper-hunt/last-run.md`, and the Task_Report records it.
- Different values (T14.3, T14.4). Two places set equal values:
  - `revisions.rs` `altered` when the stored leaf is right for the bytes but a column disagrees with the bytes (`expected_leaf == actual_leaf`).
  - `digests.rs` fewer rows than `tree_size`: `mismatch(id, d.root, d.root)`. `verification/design.md` gap 7 records this on purpose.
  - First find out why each pair is equal and record the cause in the Task_Report. If the leaf is the same but the position or the root input differs, add the field that really differs as an extra field of the finding JSON (additive, not breaking).
  - Gate: before any extra field is added, write `extra_finding_field_accepted`. It feeds a finding with an unknown extra field to console-kit (`findings.ts` and its parsing) and to the offline verifier. If either rejects it, the task stops and tells the user; it does not continue.
  - `finding_fields_show_the_difference` asserts `expected != actual` for every finding the hunt attacks and the undecodable case produce. A pair that is still equal after the cause is known is exempt and named in the Task_Report.
- Hunt (T14.5): after the three tests pass, run `scripts/tamper-hunt` and update `.kiro/workflows/tamper-hunt/last-run.md` (today four of five pass; the insert row is `fail`). The hunt's insert attack becomes the in-range insert (D2).
- Tests: `kyrbeis-verification/tests/pg_revisions.rs` (existing, uses Postgres) for the three named Db_Tests; a unit test for `RevisionUndecodable` ordering in `tests/domain_report.rs`.

## Data Models

Only one shape changes.

| Place | Today | After |
| --- | --- | --- |
| `TamperFinding` | 8 kinds | adds `RevisionUndecodable { seq }` |
| `FindingJson` (`/ledgers/{l}/verify`) | 8 `kind` values | adds `revision_undecodable` with `seq` |
| `VerificationInputs` | `revisions` | adds `undecodable: Vec<RevisionSeq>` |
| `AppError` | 5 variants | adds `HeaderDisagreement`, `HeaderUnavailable` |
| `JournalStore` port | strict `revisions` | adds `revisions_lenient`, no default body |
| Finding JSON | fixed fields | possibly one extra field (T14.4), only after `extra_finding_field_accepted` passes |
| `redaction_cases.json` | `raw`, `expected` | adds optional `setup` |

No hashing rule, preimage field or vector changes.

## Error Handling

Decisions (W2.7), all answered by the user:

- D1 (T7, T14.1): yes. `kyrbeis-ledger` gets two unit variants in `AppError` (`HeaderDisagreement`, `HeaderUnavailable`) and `JournalStore::revisions_lenient` with no default body, implemented in both the Postgres and the memory store. API effect: none for T7 (header errors answer 500 `internal`, as now).
- D2 (T14): yes. `revision_undecodable` is a new `kind` in the verify JSON; `console-kit` (`findings.ts` already falls back to "Unknown finding") and the Agent Witness web app (`findRef` ignores other kinds) are updated; outside clients are unknown.
  - The in-range insert is the injected test and the hunt's insert attack. The tail insert stays unnamed (noted in `last-run.md`).
  - Equal expected and actual values: find the cause first; show a differing field as an additive extra field only after `extra_finding_field_accepted` passes, else stop and tell the user.
- D3 (T2): yes. A symlink that leaves the repo is `outside_repo` in Rust and in the hook; the hook and its test change. Resolution uses `lstat`/`realpath` only and never reads the target.
- T5: yes, a five-year window with parallel probes inside the request cap.
- T6 needs no shape change: it reuses the existing 409 `version_conflict`.

Failure behaviour of the new code: `PathCheck` never returns an error (it returns `Redacted` when it cannot decide); the loop log line carries only fixed words and an error code; `revisions_lenient` still returns `Err` for a database failure, as the strict read does.

## Testing Strategy

The items already state their own properties, so this design adds no Correctness Properties section. Most items are one-off checks on a fixed bug, wiring or file contents, which suit example tests. Property tests are used where the input space is wide: `stable_matches_verifier_stable` (T12) and `revision_check_shared` (T9, a table plus a fast-check property). Property tests run at least 256 cases and keep counterexample seeds in `tests/regressions/`, per `testing.md`.

- Every named test is written first, run once and recorded failing for the reason given in the requirements (W1.1). Where the code already works (W1.3), the failing run is a mutation, restored with `/bin/cp -f` or `git restore`.
- Narrowest target per item (W3.1): Rust `cargo nextest run -p <crate> --test it <module>::`; hooks `node --test <file>`; web `pnpm --filter <pkg> test <file>`. Db_Tests run through `pnpm test:all`, only at the end of a task group (W3.2).
- T5 keeps the existing request-cap test passing; T14 adds `extra_finding_field_accepted` (console-kit and the offline verifier).
- Existing tests that change on purpose: `kyrbeis-pg/tests/append_block.rs` (T6); `kyrbeis-btc-headers/tests/dual_fake.rs`, `dual_stub.rs`, `kyrbeis-verification/tests/app_headers.rs` (T7); `kyrbeis-api/tests/loops.rs`, `props_loops.rs` (T8); the callers of `connect` in the files listed under T11; `tests/replay.rs` in the Witness_Crate (T2); `tests/invoice_detail.test.tsx` (T10). Each is changed in the same task as its item and named in the Task_Report.
- No file passes 280 lines (W2.3). Two files are close and need a check when touched: `kyrbeis-api/src/http/error.rs` (about 200) and `kyrbeis-verification/src/domain/digests.rs` (171).
- The final task "Final checks" runs the list in W4.2.
