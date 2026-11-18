# Design Document

## Overview

This design places each item of `requirements.md` in one owner. It states no rule again. The ids C, W1, W2 and S1 to S13 (without S6 and S11) refer to the requirements. Every item follows W1 (failing test first) and W2 (narrow runs, no commit). Limits in C apply to every item, so none of them is repeated below.

Paths are real as of reading. `skeleton/crates/` is shortened to `sk/` in this document.

## Architecture

Work is done in four groups and a final check. A group ends with `pnpm test:all` (W2.2).

```mermaid
flowchart LR
  A[Group A: hooks and Rust structure S1-S5] --> B[Group B: app boundaries S7-S9]
  B --> Cw[Group C: web S10]
  Cw --> D[Group D: helpers and pins S12-S13]
  D --> F[Final checks]
```

Group order and why:

- **Group A, S1 to S5.** The skeleton crates change first. S3 must come before S4, because `get_history` is a query that S3 moves. S2 comes before S3, so moved code is already behind narrow traits.
- **Group B, S7 to S9.** App crates only. S7 writes its golden fixture before the move. S8 needs S7 finished, since both touch the Invoices_Crate.
- **Group C, S10.** Web only. Needs nothing from other groups. It runs after B so S8's web bundle code is not edited twice.
- **Group D, S12 and S13.** Small helper moves and pins. They run last because S12 edits files that S2 and S5 changed.
- **Final checks.** `pnpm test:all`, `cargo clippy --workspace -- -D warnings`, `pnpm lint`, a line count (at most 280, C.7), a scan for em dashes and secrets, and a check that no background job runs (W2.4).

## Components and Interfaces

Each item gives the target, the new signature, and the one choice to decide.

### S1: `.kiro/hooks/scripts/secret_names.js`

- New file exports `isSecretName(base: string): boolean`. Both `block_dangerous_writes.js` and `witness_local.js` replace their pattern list with `require("./secret_names.js")`. The `secret_guard.js` and `self_test_secret.js` files are checked for a third copy and changed only if they hold the list.
- Tests: Structure_Test in `.kiro/hooks/scripts/tests/`, which reads the Redaction_Fixture rows.
- **Decision:** `secrets/` is a directory name, not a file base. `isSecretName` takes the base name only, so the directory check stays with the callers that already split paths. The table test passes both forms and records which form the fixture uses.

### S2: narrow read traits in `sk/kyrbeis-api/src/`

- `backend.rs` keeps `BoxFut`, `VerifyFut`, `SandboxFut` and `AnchorPass`. The trait is split into new files `backend/reads.rs` (or `ports_reads.rs`, to keep `backend.rs` a file and not a folder):
  - `trait LedgerReads: Send + Sync` with `get_document`, `get_history`, `list_digests`, `prove_inclusion`, `prove_consistency` (signatures as today).
  - `trait LedgerWrites` (`create_ledger`, `create_table`, `commit_block`, `issue_digest`), `trait Verify` (`verify`, `get_anchor`), `trait LoopPasses` (`ledger_ids`, `digest_pass`, `anchor_pass`), `trait SandboxOps` (the three sandbox methods, defaults kept).
  - `trait Backend: LedgerReads + LedgerWrites + Verify + LoopPasses + SandboxOps {}` with `impl<T: ...> Backend for T {}`.
- `impl_ledger_reads!` lives beside `backend_macro.rs` and is called by it and by `sandbox_macro.rs`. `SandboxPart` in `sandbox_part.rs` gets `: LedgerReads`.
- Handlers in `routes/` take `State<Arc<dyn LedgerReads>>` and the like. `AppState` (in `http/state.rs`) already holds one `Arc<dyn Backend>`.
- **Decision:** how a handler gets a narrow trait object from `AppState`. Chosen: `AppState` keeps the one `Arc<dyn Backend>` and a handler calls `state.reads()`, which returns `&dyn LedgerReads` by upcasting (stable Rust). This adds no field and no second wiring point. If upcasting fails to compile in the pinned toolchain, fall back to one `Arc` field per trait, wired in `compose.rs` only.

### S3: use cases move into the application layer

- `sk/kyrbeis-ledger/src/app/queries.rs`: `pub async fn get_head<J: JournalStore, D: DigestStore>(journal: &J, digests: &D, ledger: &LedgerId, table: &TableName, doc: &DocumentId, digest: &DigestId) -> Result<Option<RevisionRecord>, AppError>`. The `routes/head.rs` handler calls it and maps the result. If the file would pass 280 lines, the function goes to `app/head.rs`.
- `sk/kyrbeis-ledger/src/app/commands.rs`: `pub async fn digest_if_behind<J, D>(journal: &J, digests: &D, ledger: &LedgerId) -> Result<Option<DigestId>, AppError>`. Returns an id or nothing (command rule of `structure.md`). `loops/digest.rs` calls it per ledger.
- Unknown ledger and anchor ledger filter: functions `list_digests_checked` in the ledger crate and `anchor_for_ledger` in `sk/kyrbeis-anchoring/src/app/`, both called from `backend_macro.rs`.
- **Decision:** the anchor filter needs the digest's ledger. Chosen: `anchor_for_ledger` takes the `AnchorStore` and the `DigestStore` ports and does one keyed lookup. It does not list anchors (C.8).

### S4: `document_revisions`

- `sk/kyrbeis-ledger/src/app/ports.rs`, in `JournalStore`: `async fn document_revisions(&self, ledger: &LedgerId, table: &TableName, doc: &DocumentId) -> Result<Vec<RevisionRecord>, AppError>`, ordered by `seq`. Implemented in `app/memory/` and in `sk/kyrbeis-pg`.
- `get_history` in `queries.rs` calls it.
- Migration: one new file in the existing `kyrbeis-pg` migrations folder, `CREATE INDEX IF NOT EXISTS` on `(ledger_id, table_name, document_id, seq)`, written only if the first step (read the existing indexes) finds none that serves this query.
- **Decision:** whether to add the index. Chosen: check the migrations first, add only when absent, so the migration may not exist at all.

### S5: typed anchoring errors

- `sk/kyrbeis-anchoring/src/app/error.rs` (new): `pub enum AnchoringError { Anchor(AnchorError), StoreConflict, Port(String) }`. Anchoring ports return it. In the Api_Crate, one `impl From<AnchoringError> for ApiError` (placed where the other error mapping lives) keeps status codes and messages as they are.
- Upgrade step: `pub enum UpgradeFault { Parse, Verify, Domain(AnchorError), Calendar }` in `sk/kyrbeis-anchoring/src/app/`. Used in `Answer::Failed`, in confirm, and as `TickReport.errors: Vec<UpgradeFault>`.
- `domain/receipts.rs:46`: `fn len32(n: usize) -> Result<[u8; 4], AnchorError>`. `AnchorError` has `Copy`, so a new unit variant `FieldTooLong` is added to it.
- **Decision:** `Port(String)` stays for adapter faults that carry free text from outside, as `AppError` does today. Only anchor faults get their own variants, as S5 asks.

### S7: invoice document layout

- `apps/invoice-trail/crates/invoices/src/domain/json.rs` moves to `src/adapters/document.rs` (`structure.md` places serialization in adapters; `adapters.rs` already declares the module list). Bundle types become `BundleInclusion`, `BundleRevision`, `BundleDigest`.
- `domain/index.rs` returns plain structs. The new `adapters/document.rs` function `index_document(&InvoiceIndex) -> serde_json::Value` builds the value.
- Golden fixture `tests/fixtures/document_golden.json` is written from the old code first (W1.3). Test `document_bytes_unchanged` compares bytes.
- **Decision:** `app/` or `adapters/`. Chosen: `adapters/`, because the layout is a wire format and `app/` must not know `serde_json`.

### S8: one proof-bundle contract

- Rust: the existing `app/bundle.rs`, `export.rs`, `digest.rs`. Test writes `apps/invoice-trail/verifier/fixtures/bundle_golden.json` from a fixed history.
- Web: `apps/invoice-trail/web/src/lib/bundle.ts` and `covering.ts`; test `rust_and_web_bundles_identical` builds the bundle from the same history and compares bytes.
- **Decision:** who owns the fixed history. Chosen: the Rust test owns it and writes both the history input and the golden output, and the web test only reads them. If bytes differ, the first differing field goes into the Task_Report and the side that breaks the verification spec is fixed (S8.3).

### S9: Witness wire names

- `apps/agent-witness/crates/witness/src/domain/line.rs` keeps `Line` and the path re-check. A new `src/adapters/line_json.rs` has `pub fn parse_line(text: &str) -> Result<Line, WitnessError>` and holds the names `input_sha256` and `output_sha256` (lines 43 to 46 today).
- **Decision:** `Line` gets a plain constructor `Line::new(tool, path, args_hash, result_hash, ...)` that runs the re-check, so the domain keeps its own invariant. The adapter only reads fields and calls it.

### S10: web components

- `apps/invoice-trail/web/src/lib/webFetch.ts`: the fetch adapter moved out of `LazyProof.tsx`, as in Witness_Web.
- One `Status` badge export in a single file under `apps/invoice-trail/web/src/components/`, imported by `InvoiceList` and `InvoiceDetail`.
- `skeleton/packages/console-kit/src/lib/digestPick.ts`: `export function smallestCovering(digests: readonly DigestJson[], seq: number): DigestJson | undefined`. Exported from the Kit index. The Witness_Web copy in `lib/detail.ts` and the Invoice_Web copy in `lib/covering.ts` are removed.
- **Decision (made):** return `undefined`. The Kit's `defaultDigest` in the same file already returns `undefined`. Witness_Web has three callers (`sessions.ts`, `detail.ts`, `sandbox/load.ts`) and two already test `=== undefined` or `d ?`; only `load.ts` converts with `?? null`. Invoice_Web has two callers (`invoiceDetail.ts`, `app/api/bundle/[id]/route.ts`) plus `tests/bundle.test.ts` that check `=== null`. Moving to `undefined` changes three Invoice_Web lines and removes one Witness_Web conversion. The signature takes `seq: number`, so Invoice_Web callers pass `newest.seq`.

### S12: shared helpers

- `sk/kyrbeis-anchoring/src/domain/time.rs`: add `pub fn rfc3339_from_epoch(secs: u64) -> String` beside `parse_utc`. The Api_Crate `clock.rs` imports it. The Witness_Crate keeps `src/clock.rs` with its copy (pinned by `known_instants`).
- `hex = "0.4"` is added to `kyrbeis-api`, `kyrbeis-ots` and `kyrbeis-mirror` only. Their `hex(bytes)` helpers (`json/mod.rs`, `client.rs`) are replaced by `hex::encode`. App crates take no `hex` and no skeleton dependency (C.6): the Witness and Invoices helpers (`domain/ids.rs`, `app/fake_merkle.rs`) stay as they are.
- Kit `safeFromHex` becomes the `try/catch` form.
- **Decision:** `rfc3339_from_epoch` takes `u64` and `parse_utc` returns `u64`, so the round trip needs no cast. Years above 9999 are outside the 20-character form, so the generator stops at the largest epoch value `parse_utc` accepts.

### S13: pins and notes

- Read_Bounded stub test in each of `sk/kyrbeis-ots/tests/`, `sk/kyrbeis-mirror/tests/`, `sk/kyrbeis-btc-headers/tests/`, named `oversize_body_without_length_rejected`.
- `fake_jcs_matches_leaf_tests` is added to the Invoices_Crate, reading `skeleton/vectors/vectors.json` by file path in the test only (a test reading a file is not a crate dependency).
- Sandbox `tests/layering.rs` runs the ledger crate's checks. 
- `.kiro/steering/structure.md` gets one line.
- **Decision:** the three Read_Bounded copies stay as copies, because a shared crate would add a dependency among adapter crates. The stub test pins them instead. The stub is a small `axum` or raw TCP listener per crate; each crate keeps its own, to keep crates independent.

## Data Models

No stored or wire model changes (C.2, C.3). New or changed types:

| Type | Where | Item |
|---|---|---|
| `LedgerReads` and four sibling traits | `kyrbeis-api` | S2 |
| `AnchoringError`, `UpgradeFault`, `AnchorError::FieldTooLong` | `kyrbeis-anchoring` | S5 |
| `JournalStore::document_revisions` | `kyrbeis-ledger` | S4 |
| `BundleInclusion`, `BundleRevision`, `BundleDigest` | Invoices_Crate | S7 |
| `Line::new`, `parse_line` | Witness_Crate | S9 |

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system. Properties are the bridge between the requirements and machine-checked tests.*

Only three items have a rule that holds over a large input space. The other items are moves, so Structure_Tests and examples cover them.

### Property 1: RFC 3339 round trip

For any epoch second `s` in the range `parse_utc` accepts, `parse_utc(rfc3339_from_epoch(s)) == Ok(s)`.

**Validates: Requirements S12.1**

### Property 2: Document revisions equal a full scan

For any journal with any set of committed blocks, and any ledger, table and document id, `document_revisions` returns exactly the revisions a scan of the whole journal filtered by that document returns, in the same order. Runs for the in-memory store and for `kyrbeis-pg`.

**Validates: Requirements S4.1, S4.3**

### Property 3: Bundle bytes are equal

For any invoice history, the bundle JSON built by the Rust export and the bundle JSON built by the Invoice_Web route are byte-identical.

**Validates: Requirements S8.1**

## Error Handling

- A failed Failing_First_Run for the wrong reason is recorded and the test is fixed first (W1.1).
- If an item needs a route, request or reply change, work stops and the user is told (C.4).
- S5 keeps status codes and messages; the existing error-mapping tests are the guard.
- If a mutation restore is needed for a pure move, use `/bin/cp -f` or `git restore` on that file only (W1.3).

## Testing Strategy

- Test names are those in `requirements.md`. Each runs once with the narrowest target first (W2.1), for example `cargo nextest run -p kyrbeis-ledger --test it queries::`, or one `node --test` file for hooks.
- Property tests use `proptest`, at least 256 cases, with a comment `// proves S12` style id, and counterexample seeds in `tests/regressions/`. Property 3 is a fixed-history golden comparison across two languages. It is a single example by design, since the input is a pinned history, not generated; the Rust side may widen it by generating histories and writing each bundle as a case file only if the first drift is found.
- Db_Tests (Property 2 on `kyrbeis-pg`) run through `pnpm test:all` at the end of Group A.
- Structure_Tests: `hooks_share_one_secret_rule`, `handlers_take_narrow_traits`, `invoice_domain_has_no_serde_json`, `witness_domain_has_no_wire_names`, `components_define_no_fetch`.
- Web tests use the existing Vitest setup in each web app and the Kit.
