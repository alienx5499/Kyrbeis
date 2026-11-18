# Design Document

## Overview

Invoice Trail keeps each invoice as one ledger document and writes every issue, edit, cancellation and credit note as a revision through the public Kyrbeis HTTP API. A Rust crate (`invoices`) writes. A Next.js app and a one-file verifier read. Rules live in `requirements.md` and are cited as I1 to I15; this document says how. Wording stays honest: tampering is detected without the operator's help only once an anchor is confirmed.

The API was read for reference only (`kyrbeis-api/src/routes`, `requests.rs`, `json/*`). Nothing is imported from `skeleton/crates`. The agent-witness design is the model for layering, Port, adapter and web setup.

### API findings that shape the design

| # | Finding | Effect |
|---|---------|--------|
| F1 | A document id must be a lowercase hyphenated UUID. | Invoice_Id and the Index_Document id are UUIDs derived from SHA-256 (Document ids). |
| F2 | There is no list route. Existence is a GET returning `unknown_document` (404). | Listing uses the Index_Document (I9.1). Duplicate numbers are found by reading the derived id. |
| F3 | A create must omit `expected_version`. Creating an existing document, or a stale `expected_version`, returns `version_conflict` (409) and fails the whole block. | The ledger itself enforces I4.2 and I8.4 as a second line behind the pre-read. |
| F4 | A document read returns `version`, `seq`, `leaf_hash` and `canonical`, the full preimage as JSON (`canonical.data`, `canonical.meta.{actor,reason,at}`). | The adapter reads state from `canonical`. The verifier rebuilds the leaf from `canonical`. |
| F5 | `POST /digests` digests the whole journal and fails with `empty_ledger` only when there are no revisions. It is a write route (token). `GET /digests` lists all. | `export` can always obtain a covering digest when it has a token (Export). |
| F6 | `GET /anchors/{digest}` returns `unknown_anchor` (404) until an anchor row exists. States are `requested`, `pending`, `failed`, `confirmed`; `bitcoin_height`, `bitcoin_block_hash`, `proof_hex` appear only when confirmed. | 404 and non-confirmed states map to the text "not yet anchored" or the reported state. |
| F7 | `GET /proofs/inclusion?seq=&digest=` proves one revision. There is no batch form. | Proof requests grow with revisions; counts are stated in Request counts. |
| F8 | Request bodies are limited to 1 MiB. | An Index_Document is capped at 5000 entries (about 1 MB is never approached); the 5001st issue fails with `IndexFull`. |
| F9 | Write routes need `Authorization: Bearer`; reads need none. Errors are `{error, message}`. | The token lives only in the Ledger_Adapter (I13.4). |
| F10 | Table names are `[a-z0-9_]{1,63}`; creating an existing table returns `table_exists` (409). | I8.1 treats it as created. |

## Architecture

```mermaid
flowchart LR
  CLI[invoices binary main] --> APP[application: commands and queries]
  APP -->|Port trait| AD[Ledger_Adapter HTTP]
  AD --> API[Kyrbeis API]
  WEB[Web_App server components, GET only] --> API
  CLI -. export .-> B[(bundle.json)]
  B --> V[verify.html offline]
```

Layers follow `structure.md` (I15.1). `domain` has no IO and no async. `app` depends on the `Port` trait only. `main.rs` is the only place concrete types are built (I15.3). Commands (`business create`, `issue`, `edit`, `cancel`, `credit-note`, `seed`) return an `InvoiceId` or an error. Queries (`build_bundle`, reads) never write.

## Components and Interfaces

### Crate layout (`apps/invoice-trail/crates/invoices`)

Every file is 280 lines or fewer (I15.5). Dependencies: `tokio`, `reqwest`, `serde`, `serde_json`, `sha2`; dev: `proptest`. No `skeleton/crates` dependency and no `uuid` crate (I15.4); UUID formatting is a local helper.

```
src/
  lib.rs, main.rs                     main.rs reads env, builds adapters, runs a command (only wiring)
  domain/
    mod.rs, error.rs                  DomainError: one named variant per rejection
    money.rs                          Paisa(i64), parse/print, limit 2^53 (I6)
    gstin.rs                          Gstin, StateCode (I7)
    fy.rs                             InvoiceDate, FinancialYear (April-March)
    number.rs                         InvoiceNumber (1-16 of A-Z a-z 0-9 / -)
    tax.rs                            div_round_half_up, tax split (I1, I2)
    invoice.rs                        Invoice, Line, Totals, build(), Status
    change.rs                         edit, cancel rules and Change{reason, editor} (I3, I5.1)
    credit_note.rs                    credit_note_of(original, new_input) (I5.2)
    ids.rs                            invoice_id, index_id, uuid_from_sha256 (I4)
    index.rs                          IndexEntry, Index, push/replace (I9)
    json.rs                           Invoice <-> serde_json::Value (document body)
  app/
    mod.rs, port.rs                   Port trait, view structs, PortError
    config.rs                         Config, missing-variable check (I13)
    business.rs, issue.rs, edit.rs, cancel.rs, credit_note.rs
    digest.rs                         find_covering_digest (query), issue_covering_digest (command)
    bundle.rs                         build_bundle (query, pure over views) (I10)
    export.rs                         export_invoice (query): find_covering_digest, then build_bundle
    seed.rs, seed_data.rs             demo business (I12)
    fake.rs                           in-memory Port (cfg(any(test, feature = "test-support")))
  adapters/
    mod.rs, http_port.rs, wire.rs     Ledger_Adapter; wire.rs is the only file with API JSON shapes (I15.2)
    token.rs                          Token newtype, Debug prints [redacted] (I13.4)
    input.rs                          reads input JSON files into domain inputs
tests/
  main.rs                             modules: tax, money, ids, changes, ledger_layout, seed, bundle, config, env_example, structure
  http.rs                             Ledger_Adapter against a local fake HTTP server (feature "http")
  regressions/
```

### Port

```rust
pub trait Port {
    async fn create_ledger(&self, name: &str) -> Result<String, PortError>;          // command
    async fn create_table(&self, name: &str) -> Result<(), PortError>;               // table_exists = Ok
    async fn read(&self, table: &str, id: &str) -> Result<Option<Stored>, PortError>; // None on 404
    async fn commit(&self, writes: Vec<Write>) -> Result<(), PortError>;             // one block
    async fn history(&self, table: &str, id: &str) -> Result<Vec<RevisionView>, PortError>;
    async fn digests(&self) -> Result<Vec<DigestView>, PortError>;
    async fn issue_digest(&self) -> Result<(), PortError>;                           // command
    async fn inclusion(&self, seq: u64, digest_id: &str) -> Result<InclusionView, PortError>;
    async fn anchor(&self, digest_id: &str) -> Result<Option<AnchorView>, PortError>; // None on 404
}
```

`Stored { version, seq, data }`. `Write { table, document_id, data, actor, reason, expected_version: Option<u64> }` (always `put`; no delete variant exists, I5.3). `PortError` is `Unreachable | Rejected(code) | Conflict`, never holding the token or URL. The in-memory fake implements the real contract: create-only, `expected_version` check, atomic block, versions from 0 (I8.3), so tests exercise real logic.

### Ledger_Adapter mapping

| Port method | Route | Notes |
|-------------|-------|-------|
| `create_ledger` | `POST /ledgers` `{"name"}` | 201 `{id}`. Name is `invoice-trail-` plus the lowercase GSTIN (I8.1). |
| `create_table` | `POST /ledgers/{l}/tables` | 409 `table_exists` is Ok. |
| `read` | `GET /ledgers/{l}/documents/{t}/{id}` | `version`, `seq`, `canonical.data`. |
| `commit` | `POST /ledgers/{l}/blocks` `{"writes":[...]}` | Each write: `table, document_id, op:"put", data, actor, reason, expected_version?`. `actor` is the editor, `reason` the reason (I3.2). |
| `history` | `GET .../documents/{t}/{id}/history` | Whole `canonical`, `leaf_hash`, `seq`, `version`. |
| `digests`, `issue_digest` | `GET`/`POST /ledgers/{l}/digests` | |
| `inclusion` | `GET .../proofs/inclusion?seq=&digest=` | |
| `anchor` | `GET .../anchors/{digest}` | 404 gives `None`. |

`Authorization: Bearer` goes on `POST` only. Timeout 30 s. Path segments are percent-encoded. `version_conflict` becomes `Conflict`; every other code `Rejected(code)`.

### Configuration and the ledger id (I13)

`Config::from_env` takes a lookup closure, reads `KYRBEIS_API_URL`, `KYRBEIS_API_TOKEN`, `INVOICE_TRAIL_LEDGER_ID`, and returns one error naming every missing variable before any adapter is built. `business create` needs only the first two and prints the new id for the operator to store in `.env`. `seed` with an empty Ledger_Id exits with the "run `business create` first" message (I12.4).

The web finds the ledger the same way agent-witness does: server-side `readConfig(env)` reads `KYRBEIS_API_URL` and `INVOICE_TRAIL_LEDGER_ID` from the environment, not from the URL. Reason: a ledger id in the URL would let any link point the app at another ledger; one app serves one business.

`.env.example` gets the line `INVOICE_TRAIL_LEDGER_ID=` (I13.2). The test `tests/env_example.rs` (module of `tests/main.rs`) reads `../../../../.env.example` from `CARGO_MANIFEST_DIR` and asserts that line exists with an empty value and that no line in the file has a non-empty value.

## Data Models

### Document ids (answers F1)

`uuid_from_sha256(bytes)` = SHA-256 of `bytes`, first 16 bytes, written as lowercase hex in 8-4-4-4-12 groups. No version or variant bits are set; the API checks only the lowercase hyphenated pattern.

- **Invoice_Id** input bytes: UTF-8 of `<gstin>|<fy>|<number>`. `gstin` is the 15 uppercase characters, `fy` is the starting year in decimal with no padding (`2025`), `number` is the number as entered. A number never contains `|` (its character set is fixed), so the join is unambiguous.
- **Index_Document id** input bytes: UTF-8 of `index|<fy>`. It does not need the GSTIN: a ledger holds one business, so the web can compute it from the Financial_Year alone. `index` is not a valid GSTIN, so it cannot equal an Invoice_Id input.
- The web computes the same index id with Web Crypto (`crypto.subtle.digest`). A shared vector file `apps/invoice-trail/verifier/fixtures/ids.json` lists inputs and expected UUIDs and is read by both the Rust and the TypeScript tests.

### Money (I6)

Domain: `Paisa(i64)`, rates `Bps(u32)`, quantity `u32` whole units. Input and print text is rupees: `-?(0|[1-9]\d*)(\.\d{1,2})?` parses; print always writes two decimals. Three or more decimals, or an absolute value of 2^53 paisa or more, is a named error. Ledger documents store each amount as a paisa integer in a string (`"12345678"`), so the web formats from paisa strings (I14.4) and no JSON number holds money.

One rounding function: `div_round_half_up(num: i128, den: i128) -> i128`, called per line and per tax head, in `i128` so a product never overflows; the result is checked against 2^53 afterwards.

- taxable = quantity x rate.
- Inter-state: `igst = round(taxable * bps / 10000)`, `cgst = sgst = 0`.
- Intra-state: `cgst = sgst = round(taxable * bps / 20000)` (half rate computed in the denominator, so an odd `bps` loses nothing before rounding).
- total = sum of taxable + sum of cgst + sgst + igst (I2.2).
- Credit note: build the positive invoice, then negate every amount. Taxes are therefore the exact mirror of the rounding of the positive lines, not a second rounding of negative numbers.

### Document shapes (`data` of each revision)

```
invoices/<invoice_id>:
{ "kind": "invoice" | "credit_note", "number", "financial_year": 2025, "date": "YYYY-MM-DD",
  "status": "issued" | "cancelled",
  "seller": {"gstin","name"}, "buyer": {"gstin": null|"...","name"},
  "place_of_supply": "27",
  "lines": [{"description","hsn","quantity": 3,"rate":"100000","gst_bps":1800,
             "taxable":"300000","cgst":"27000","sgst":"27000","igst":"0"}],
  "totals": {"taxable","cgst","sgst","igst","total"},
  "credit_note_of": null | "<number>" }

index/<index_id>:
{ "kind": "index", "financial_year": 2025,
  "entries": [{"invoice_id","number","date","buyer","total","status","kind"}] }
```

`quantity`, `financial_year` and `gst_bps` are JSON integers (the canonical writer accepts integers, rejects floats). Entries are in issue order; the web sorts once. Cancellation keeps the same body with `status: "cancelled"` (I5.1).

### Bundle JSON (I10)

```
{ "format": "invoice-trail-bundle", "version": 1,
  "document_id", "newest_version", "newest_seq", "number",
  "current": { <data of the newest revision> },
  "revisions": [ { "seq", "version", "leaf_hash", "canonical": { <full preimage JSON> },
                   "inclusion": { "leaf_index","tree_size","path":[hex...] } | null } ],
  "digest": { "id","tip_seq","tree_size","root" } | null,
  "anchor": { "state", "bitcoin_height"?, "bitcoin_block_hash"?, "proof_hex"? } | "not yet anchored" }
```

Editor, reason and time are inside `canonical.meta`, so there is no unprotected copy. `current` is a convenience copy; the verifier checks it equals the newest revision's `canonical.data`. One digest covers all revisions, since it covers the newest. `digest: null` and `inclusion: null` occur only in bundles made by the web when no digest covers the newest revision; `invoices export` never produces them.

## Command flows and request counts (I8, I9, I15.6)

| Command | Requests | Reason |
|---------|----------|--------|
| `business create` | 3 | `POST /ledgers`, then `POST /tables` for `invoices` and `index`. |
| `issue` | 3 | `GET` invoice (must be 404, I4.3), `GET` index (version or 404), `POST` block with invoice (create) and index (I9.2). |
| `edit`, `cancel` | 3 | `GET` invoice (stored `version`, I8.3; status check I5.1), `GET` index, `POST` block with both writes. |
| `credit-note` | 4 | `GET` original (must exist, not cancelled), `GET` new number (must be 404), `GET` index of the new note's Financial_Year, `POST`. |
| `export` | 3 + N, plus 2 or 3 with a token | N = revisions. With a token, `main` first runs the command: `GET` history, `GET` digests and, only if none covers the newest revision, `POST` digest. Then the query: `GET` history, `GET` digests, N inclusion proofs (no batch route, F7; at most 8 in flight), `GET` anchor. |
| `seed` | 1 to 5 | See Seed. |

Each document is read once per command. Commands never loop over invoices. Index writes use the version from the read just before, so a concurrent writer gives `Conflict` and nothing is written (I8.4). Credit notes of a cancelled original are rejected (`OriginalCancelled`; see gaps).

### Export

Export is split in two. The command `issue_covering_digest` calls `issue_digest` once unless a digest already covers the newest revision; `main` runs it only when a token is set. The query `export_invoice` never writes: `find_covering_digest` picks the digest with the smallest `tip_seq >= newest seq` (a new digest covers the whole journal, so it covers the newest revision, F5), then `build_bundle` builds the bundle from the views. Without a covering digest, export fails with `NoCoveringDigest` rather than writing a bundle that has no proofs. The anchor comes from `GET anchor` for that digest; 404 gives the text "not yet anchored"; other states are reported as they are. Anchor confirmation is never awaited.

### Seed (I12)

The demo uses one Financial_Year, fixed numbers and dates. Phase 1 issues all demo invoices in one block with the index. Phase 2, in a second block, edits one invoice, cancels another and issues one credit note, with the index update. `seed` reads the Index_Document once. If the credit note's number is listed, it writes nothing. If only phase 1 is present, it reads the two target invoices (for their versions) and runs phase 2. Fresh ledger: 1 read, 1 block, 2 reads, 1 block. Rerun: 1 read, 0 writes (I12.3).

## Verifier and bundle checks (I11)

`apps/invoice-trail/verifier/` is a pnpm package with `src/check.ts` (pure `verifyBundle`), `src/ui.ts` (file picker, results table), `src/template.html`, `build.mjs`, `verify.html` (built output, committed) and `fixtures/`.

- `build.mjs` uses esbuild to bundle `ui.ts` and the imports from `@kyrbeis/hash` (`canonicalPreimage`, `leafHash`, `verifyInclusion`, `fromHex`) into one IIFE, escapes `</script`, and writes it into the template. The hash code is never copied by hand (I11.1). The template carries a CSP `default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'`, which also blocks network access.
- `verifyBundle` returns one result per revision: `verified` or `failed` with a reason. For each revision it checks: the leaf hash equals `leafHash(canonicalPreimage(canonical))` and `leaf_hash`; `canonical.document_id` and `canonical.seq` match the bundle and `inclusion.leaf_index`; `verifyInclusion` against `digest.root` with `tree_size`; seq strictly increases and `version` runs 0, 1, 2 so a reorder fails the affected revisions; the digest `tip_seq` covers each seq. It also fails the whole bundle if `current` differs from the newest `canonical.data`. The anchor is shown as reported with its Bitcoin block when present.
- Money in the verifier is shown as received strings; no numeric parsing of amounts. `no_float_in_verifier_money` greps its sources for `parseFloat`, `toFixed`, `Number(` (I6.6).
- Tests: `verify_html_is_up_to_date` rebuilds and compares; `verify_html_makes_no_network_request` greps for `fetch(`, `XMLHttpRequest`, `http:`/`https:` source URLs and `src=`.

The bundle sample `fixtures/bundle.sample.json` is written by the Rust test `bundle_holds_every_revision_and_proof` against the real fake-Port journal with a real Merkle root computed in the test by a small local tree function, and read by the Node tests, so both sides agree on the shape. The Merkle helper in the Rust test is test code only and is checked against vectors from `skeleton/vectors/vectors.json` read as data.

## Web app (`apps/invoice-trail/web`)

Next.js 16, TypeScript, package `@kyrbeis/invoice-trail-web`, same scripts and dev dependencies as agent-witness web. Dependencies: `@kyrbeis/console-kit`, `next`, `react`. Files 280 lines or fewer.

```
src/app/layout.tsx                 ThemeScope, light and dark
src/app/page.tsx                   business view (server component), ?fy=2025
src/app/invoices/[id]/page.tsx     CA view (server component)
src/app/api/proof/route.ts         GET ?seq&digest : one inclusion proof (lazy older proofs)
src/app/api/bundle/[id]/route.ts   GET : builds and returns the Bundle file
src/lib/config.ts                  readConfig(env): KYRBEIS_API_URL, INVOICE_TRAIL_LEDGER_ID
src/lib/client.ts                  createApiClient from console-kit (GET only, no token)
src/lib/translate.ts               the translation layer: API JSON -> InvoiceRow[], InvoiceView
src/lib/index-id.ts                indexId(fy) with Web Crypto, same bytes as Rust
src/lib/inr.ts                     formatInr(paisaString)
src/lib/diff.ts                    changed fields between two revision data objects
src/lib/bundle.ts                  assembleBundle(views) -> Bundle (same shape as Rust)
src/components/InvoiceList.tsx, InvoiceDetail.tsx, RevisionBlock.tsx, LazyProof.tsx
```

- **Business view** (I14.2): 1 request, `document(ledger, "index", indexId(fy))`. A 404 means the empty state. The default Financial_Year is computed from today's date; the `fy` query value is validated as four digits. Rows are sorted once by date then number; the footer total is a `BigInt` sum, so no float appears (I6.6).
- **CA view** (I14.3, I9.4): four requests regardless of revisions or lines: `history`, `digests`, `inclusionProof` for the newest revision against the smallest covering digest, and `anchor`. Older revisions render `RevisionHistory` rows; their `ProofPath` loads on click through `LazyProof`, which calls the app's own `/api/proof` (a GET), so there is no CORS dependence and the page-load count stays fixed. With no covering digest, ProofPath and AnchorBadge show their empty states.
- **Bundle button**: a link to `/api/bundle/[id]`, a user-initiated GET that makes 3 + N requests on the server (history, digests, N proofs, anchor) and never writes. Without a covering digest it returns `digest: null`.
- **States** (I14.5): `loading.tsx` shows console-kit `LoadingView`; an empty index or history shows the empty state; any `ApiError` shows console-kit `ErrorView` and no data.
- **Indian money** (I14.4): `formatInr(s)` takes a paisa integer string with optional `-`, left-pads to at least three digits, splits the last two as paise, groups the rupee digits as the final three then pairs from the right, and prefixes `₹`. String and `BigInt` operations only. `"12345678"` gives `₹1,23,456.78`.
- **Layout** (I14.6): single column, `min-width: 0`, hashes through `HexValue`; a style test checks no fixed width above 320 px.

## Repo edits (I15.7 to I15.9)

- `Cargo.toml`: members `["skeleton/crates/*", "apps/agent-witness/crates/*", "apps/invoice-trail/crates/*"]`.
- `pnpm-workspace.yaml`: add `"apps/invoice-trail/web"` and `"apps/invoice-trail/verifier"` (the existing `"apps/*"` matches only `apps/invoice-trail`, which has no package).
- `Dockerfile`: add `COPY apps/invoice-trail/crates apps/invoice-trail/crates` after the agent-witness line so cargo can load the workspace.
- `.dockerignore` is a deny list that does not exclude `apps/`, so no change is needed (see gaps).
- `.env.example`: add `INVOICE_TRAIL_LEDGER_ID=`.
- Fixtures use fake GSTINs of the right shape and no real names; no token-like value appears anywhere.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Tax heads follow the place of supply

*For any* seller State_Code, place of supply, taxable value and rate, equal states give `igst = 0` and `cgst = sgst`, and different states give `cgst = sgst = 0` and an `igst` equal to the rounded full-rate tax.

**Validates: Requirements I1.1, I1.2**

### Property 2: Totals are exact

*For any* generated lines (quantity, rate, `gst_bps`) and any pair of states, each line's taxable value equals quantity times rate, and the invoice total equals the sum of all taxable values plus all cgst, sgst and igst values, with no remainder.

**Validates: Requirements I2.1, I2.2, I2.3, I2.4**

### Property 3: Credit note mirrors the original

*For any* valid invoice, the credit note built from its lines has every line amount, tax head and total equal to the negation of the original's.

**Validates: Requirements I5.2**

### Property 4: Amount text round trip

*For any* paisa value below 2^53 in absolute value, printing it and parsing the result gives the same value, and printing the parsed value gives the identical string.

**Validates: Requirements I6.7**

### Property 5: Out-of-range amounts are rejected

*For any* amount text with three or more decimal places, or whose absolute value is at least 2^53 paisa, parsing returns a named error and no value.

**Validates: Requirements I6.3, I6.4**

### Property 6: Blank reasons write nothing

*For any* string made only of whitespace (including empty), `edit` and `cancel` return a named error and the fake Port records zero writes.

**Validates: Requirements I3.1**

### Property 7: Ids are valid and deterministic

*For any* valid GSTIN, Financial_Year and number, `invoice_id` is a lowercase hyphenated UUID, and calling it twice gives the same value.

**Validates: Requirements I4.1, I4.2**

### Property 8: Any tampering is detected by the verifier

*For any* valid bundle and any single change to a revision's amount, reason, date, or to the order of two revisions, `verifyBundle` reports `failed` for at least one revision.

**Validates: Requirements I11.2, I11.3, I11.4**

### Property 9: Indian formatting groups correctly

*For any* paisa integer string, `formatInr` output with the `₹`, commas and the point removed equals the digits of the input padded to three digits, the part before the point groups as 2-digit groups ending in one 3-digit group, and the fraction is exactly two digits.

**Validates: Requirements I14.4**

## Error Handling

| Condition | Result | Req |
|-----------|--------|-----|
| Bad amount, GSTIN, State_Code, number, date | named `DomainError`, nothing written | I6, I7 |
| Empty reason or missing editor | named error, nothing written | I3.1 |
| Edit or cancel of a cancelled invoice; credit note of a cancelled original | named error, nothing written | I5.1 |
| Number already used in the Financial_Year | `DuplicateNumber` before any write; ledger `version_conflict` is the backstop | I4.3 |
| Stale version or concurrent writer | `Conflict`, block not committed | I8.4 |
| Missing configuration | non-zero exit, message names each variable, no request | I13.3 |
| Index at 5000 entries | `IndexFull`, nothing written | F8 |
| Export without covering digest and without token | `NoCoveringDigest` | Export |
| Web request failure | console-kit `ErrorView` only | I14.5 |

The token type prints `[redacted]` in `Debug` and never appears in `Display` or errors (I13.4).

## Testing Strategy

Tests are written and run failing before code (testing rules). `proptest` runs 256 cases for Properties 1 to 7; `fast-check` runs at least 256 runs for Properties 8 and 9. Each carries `// proves I<n>` and a tag `Feature: invoice-trail, Property <n>: <title>`. Counterexample seeds go to `tests/regressions/`. The fake Port implements the real contract, so no test mocks the answer under test.

Example, integration and smoke tests use the names listed in the requirements (I1 to I14 "Proved by" lines), plus these structure checks in `tests/structure.rs` for I15: `domain_has_no_io_or_async`, `no_skeleton_crate_dependency`, `adapters_built_only_in_main`, `files_at_most_280_lines` (crate, web and verifier sources), `no_delete_op_sent` (adapter test), `request_counts_match_design` (the fake Port counts calls per command and asserts the table above), `repo_edits_present`. `tests/http.rs` (feature `http`) drives the Ledger_Adapter against a local fake HTTP server: routes used, bearer on POST only, `table_exists` treated as success, and the token absent from every error. Web tests (vitest, jsdom, fake fetch, no network) cover both views in loading, empty, error and filled states, and `₹1,23,456.78`.

## Gaps and departures from the requirements

1. **Export and digests (I10, I12):** issuing a covering digest is a separate command that runs only with a token; the export itself is a query and never writes.
2. **Per-revision proofs on the web (I9.4 vs I14.3):** one proof per revision on page load would make the request count grow with revisions. The design loads the newest proof on page load and the others on click; confirm this reading of I14.3.
3. **Credit note of a cancelled invoice:** not covered; the design rejects it (`OriginalCancelled`).
4. **Editor for `issue` and `credit-note`:** I12 gives `--editor` only to `edit` and `cancel`. Issue and credit note use the fixed actor `invoice-trail`.
5. **Quantity:** whole units only (`u32`), so quantity times rate stays exact. Fractional quantities are not supported.
6. **Amount encoding:** input files use rupee text (`"1234.50"`); ledger documents store paisa strings (`"123450"`). I6.5 and I14.4 allow this but do not say it.
7. **`.dockerignore` (I15.8):** needs no edit, since it excludes no `apps/` path.
8. **Index size cap:** 5000 entries per Financial_Year (F8). Not in the requirements.
9. **`pnpm-workspace.yaml`:** also gains the verifier package, which I15.8 lists only as the file.
10. **`kyrbeis-api` `tests/config.rs` VARS list** is not touched; I15.7 forbids it, and `INVOICE_TRAIL_LEDGER_ID` is read only by this app.
