# Design Document

## Overview
This design says how each rule of `requirements.md` (H1 to H21) is met. It does not repeat the rules or the required test lists. Most work is small edits plus tests. Four items need a real design choice: H2 (blocked, see "Decision needed"), H5 (proxy rule and memory sandbox), H12 (Path_State storage) and H13 (one address).

Two facts from reading the code shape the plan:
- `verify.ts` already holds both size checks (step 4a and the final `s === 0`), and `check.ts`, `revision.ts`, `money.rs`, `inr.ts` and `auth.rs` already behave as H3, H4, H6, H7 ask. Those tests pin existing behaviour. H18.2 would call them wrong because they pass at once. This design treats the mutation run as their failing-first run: remove the named check, see the named test fail, record that line, restore it (see Risks).
- These items are real bugs and fail first without a mutation: H2.3, H5.1 and H5.2, H5.5 (no memory sandbox backend), H8.1, H10.4, H11.5 (`changedFields`), H12, H13.

## Architecture
Layering stays as in `structure.md`. New code lands only here:
- Rust API: `config.rs` reads one new env; `http/state.rs` carries it; `sandbox.rs` uses it; `compose.rs` and `main.rs` stay the roots. A new `memory_sandbox.rs` sits next to `memory_wiring.rs` (test wiring, no adapter types).
- TypeScript: pure helpers in each app's `src/lib/`; the verifier stays free of IO.
- Scripts and config at the repo root: `biome.json`, `scripts/test-all.sh`.

Order is fixed by H20.1, with two departures: H21 after H15, then H17. Dependencies between tasks: H16 before every Db_Test run; H10 before H11 (fixtures reuse vector helpers); H12 before H13 (both touch the Agent Witness web); H14 before H15 (Kit manifest).

## Components and Interfaces

### Per-requirement how
| Req | How | Test seam (why it can fail first) |
|---|---|---|
| H1 | Root dev dependency `@biomejs/biome` 2.6.6, `biome.json`, three scripts, CI step, one line each in `tech.md` and `testing.md`. Three separate tasks: add, format pass, hand fixes. | `pnpm lint` exits non-zero before the format pass and zero after. |
| H2 | Blocked. See "Decision needed". Only `tip_seq_must_match_tree_size` can go ahead. | Digest with `tip_seq` 4 and `tree_size` 9 passes `readDigest` today. |
| H3 | Tests only in `skeleton/packages/hash/tests` and `kyrbeis-ledger/tests`. | Mutation: delete step 4a, delete final `s === 0`, delete step-7 `s === 0`. Rust flip test loops sizes 1..=64 and every path index. |
| H4 | `check.test.ts`, `ui.test.ts` (jsdom) in `apps/invoice-trail/verifier/tests`. Each test builds a valid bundle from the existing fixtures, changes one thing, asserts the exact reason. | Mutation per check in `check.ts` and `revision.ts`. `readDigest` stays; no source change expected. |
| H5 | See "H5 design". | See there. |
| H6 | One source-grep test in `kyrbeis-api/tests/auth.rs`: needs `ct_eq`, rejects `==` or `!=` on lines of `auth.rs` outside comments. | Replace `ct_eq` with `==` in a scratch copy of the text inside the test (a negative case on a string) and assert the checker rejects it. |
| H7 | Tests only (`invoices/tests/money.rs`, `tax.rs`, `web/tests/inr.test.ts`). | Mutation: change `+ den` rounding to `+ den - 1`; loosen the regex in `formatInr`. |
| H8 | Add `skeleton/test-support/require_db.rs` and include it with `#[path]` in the three skip helpers (`kyrbeis-pg/tests/common/mod.rs`, `kyrbeis-api/tests/support/sandbox_rig.rs`, `kyrbeis-verification/tests/support/pg.rs`); `props_anchor_stale.rs` calls the pg helper. The OTS fixture test asserts `Path::exists` and fails when missing. Remaining H8 items are tests over existing code. | `pg_tests_fail_when_required_db_missing` calls the helper directly with a fake env lookup and expects a panic. The helper takes `(lookup, names)` so no process env is mutated. |
| H9 | Tracing capture: a 20-line `tracing::Subscriber` in the test (tracing is already a dependency; no `tracing-subscriber`). Startup text: run the `kyrbeis-api` binary via `CARGO_BIN_EXE_kyrbeis-api` with fake secrets and a bad config, read stderr. Grep tests use `include_str!`/`read_dir`, like `tests/layering.rs`. | Add a fake secret to a `tracing::warn!` field in a scratch case and see the capture catch it (negative case). |
| H10 | See "H10 design". | See there. |
| H11 | See "H11 design". | See there. |
| H12 | See "H12 design". | `missing_path_is_no_file` fails: `PathField` has no `NoFile` variant. |
| H13 | See "H13 design". | `every_href_stays_inside_base_path` fails: no Base_Path exists. |
| H14 | Copy files, update `ART` in `console-kit/src/art.ts` from the real file sizes (a small node script run once, not kept), `qualities: [75, 95]`, `quality={95}` in the three `ArtImage.tsx`. Every `Image` goes through `ArtImage`, so `sizes` is already required by its props type. | Test reads `public/art` with `node:fs`, compares each file's pixel size (webp/png header read by a 20-line helper) to `ART`. |
| H15 | Item by item in the web apps and Kit. `ThemeSwitch` sync: lift state to a `ThemeProvider` in `theme.tsx` (it already exists) or listen to a `storage`-style custom event; the test mounts two switches. Stylesheet tests: add `ruleBody(css, selector)` in console-kit tests and use it. | Each item gets a named test; most fail on current copy or class names. |
| H16 | See "H16 design". | See there. |
| H17 | Source-scan tests, `include_str!`/`read_dir`; TS ones use `node:fs`. `verification_files_are_at_most_280_lines` and `kyrbeis_pg_layering` may fail on current files; if so, split the file in the same task. `http_deps_are_optional_behind_feature` reads both `Cargo.toml` files. | Each scan has a negative case on an in-memory string. |
| H21 | See "H21 design". | `header_is_flush_to_viewport` fails: `.kk-root` has `padding:var(--space-4)` in `css/base.ts`. |
| H18 to H20 | Process rules. The Task_Report goes in the task's commit message and in the report before "Final checks". | n/a |

### Decision needed: H2 (work stops at this task, H2.4 and H19.2)
What the API returns today:
- `RevisionJson`: `seq`, `table`, `document_id`, `version`, `deleted`, `superseded`, `leaf_hash`, `canonical`. History is "as of now", ordered.
- `DigestJson`: `id`, `tip_seq`, `tree_size`, `root`, `issued_at`. Nothing about any one document.
- `InclusionJson`: `leaf_index`, `tree_size`, `leaf_hash`, `path`. One proof per revision and digest.

Can the current API bind a Bundle to the newest version offline? **No.** A Digest commits to every leaf hash, but a leaf hash does not name its document, so a holder cannot tell whether a leaf between a document's last included `seq` and `tip_seq` belongs to the same document. Dropping the newest revision and rewriting `current` leaves a Bundle whose every proof still verifies. The hashing rules (preimage fields, Vectors) are fixed, so the proof cannot be moved into the leaf.

No API field alone fixes this, because every field in a Bundle file can be edited by the person who holds it. Options for the user:
1. **Bundle claim, no API change.** The web writes `newest_version` and `newest_seq` into the Bundle (bundle `version` stays 1, additive). The Verifier fails a Bundle whose list does not end there. This catches an edit that forgets the claim, not one that rewrites it too. The note (H2.5) says so. Old Bundles without the claim fail with "no newest-version claim".
2. **Additive API read.** `GET /ledgers/{l}/documents/{t}/{id}/head?digest={id}` returns `{ version, seq, leaf_hash, inclusion }` for the newest revision of the document with `seq <= tip_seq`. It adds a route and breaks no client. A CA who fetches this live from the operator's API gets a check the file holder cannot forge; a file alone still cannot.
3. **Leave H2.1 to H2.3 out** and keep only the honest note and `tip_seq_must_match_tree_size`.

Recommendation: 1 now (it meets H2.3 as tested) plus 2 later if the CA flow needs a live check.

#### H2 option 2 (head route)

- Route: `GET /ledgers/{l}/documents/{t}/{id}/head?digest={id}` in `kyrbeis-api` (also an MCP tool) is a query. It returns the newest revision of the document with `seq <= tip_seq` of the given digest, plus its inclusion proof (`HeadJson`). `ApiClient.head` and `HeadJson` in console-kit call and type it.
- CA view check: the CA view compares the Bundle against the newest digest chosen by highest `tip_seq`, so any revision written up to that digest, not only the one a Bundle claims, is caught if missing.
- Finding kind: `revision_missing`.
- Request count: the CA view makes 5 GET requests when a covering digest exists (was 4), and 2 when none exists. Task order: `tip_seq_must_match_tree_size` first, then stop and ask. No work on `truncated_bundle_is_flagged` starts before the user chooses.

### H5 design
- **Config.** `Config.trusted_proxy: bool`, true only when `KYRBEIS_TRUSTED_PROXY` is exactly `1` (`config.rs`). `HttpConfig.trusted_proxy` copies it in `main.rs`; `router_with_clock` passes it into `SandboxGate`/`AppState`.
- **Rule (H5.1, H5.2).** `client_ip(headers, socket, trusted: bool)`: when `trusted`, header first then socket; else socket only. The existing property in `tests/sandbox_ip.rs` gains the `trusted` input and an oracle for both values.
- **Render.** `render.yaml` gets `KYRBEIS_TRUSTED_PROXY` with `value: "1"`; `.env.example` lists the name empty.
- **Memory sandbox backend (H5.5).** `memory_sandbox.rs`: `MemorySandbox` holds `MemoryJournalStore`, `MemoryDigestStore`, `MemorySandboxRegistry`, `MemoryClock`, `MemoryIds` and a `MemoryTamperer` (counts calls, implements `Tamperer`). `impl_sandbox_part!(MemorySandbox)` expands it, as for `PgSandbox`. `MemoryWiring::with_sandbox() -> Arc<RoutedBackend>` wraps the real memory wiring and the memory sandbox. `RoutedBackend` is already public and generic over `Arc<dyn Backend>` and `Arc<dyn SandboxPart>`, so no production type changes.
- **Content-Length (H5.6).** `body.rs` already answers 413 from the header before `to_bytes`. The test sends a request with `Content-Length: 1048577` and a body stream that never yields; it must return within a timeout. If it passes, mutant 30 is the missing assertion, not a code gap.
- **No anchoring (H5.7).** Test uses the memory sandbox: create, call `digest_pass` and `anchor_pass` on the routed backend, then assert the real `MemoryWiring` stores, outbox, anchor store and mirror hold nothing for the sandbox id.

### H10 design
- Only `generate.mjs` gains a block, appended after the existing entries, writing new entries at the end of each list. A guard test pins SHA-256 of the canonical text of the 4 existing `leaf_tests`, the node, empty root and 2 `reject_tests`, so any change to an old entry fails (H10.1). First step of the task: run the generator and confirm it reproduces the current file byte for byte; if not, append with a one-off script instead.
- `HashError` codes: Rust has six, TypeScript seven (`InvalidString` for a lone surrogate, which serde cannot parse). New reject entries get one per code. The `InvalidString` entry carries `"only": "ts"`; the Rust test skips entries with `only` set and asserts the Rust codes covered equal the six enum variants. Rust test maps each variant to its own name with no `_` arm (a new variant then fails to compile); the TS test already compares `code`.
- Both tests walk the whole file, so "every vector checked" is by construction. Each also asserts the count of vectors loaded equals a count computed from the file's keys, so a skipped list fails.
- `canonical_top_level_keys_appear_in_utf16_order` builds a preimage, canonicalises it, parses the key positions out of the bytes, and compares with a UTF-16 sort. It replaces the self-comparing test in `rules.rs`.
- New leaf vectors: canonical text is produced by `generate.mjs`'s own encoder, then checked by Rust and TypeScript independently. The prefix test reads the same file.
- `vectors.json` is 254 lines now and will pass 280. It is data, generated; H19.5 is read as "source files" (Risks).

### H11 design
- **Fixtures.** A Rust test `kyrbeis-api/tests/web_fixtures.rs` drives the memory-wired router through one request per route used by the web apps (ledger read, document, history, digests list, inclusion, anchor, verify, sandbox) and writes the reply bodies to `skeleton/fixtures/api/<route>.json`. A second test reads the committed files and fails if a fresh reply differs, so CI catches drift without writing. Regenerate with `UPDATE_FIXTURES=1 cargo test -p kyrbeis-api web_fixtures`. Values are the memory wiring's fake ids and a deterministic clock, so nothing secret.
- **Loading.** `skeleton/packages/console-kit/tests/support/fixtures.ts` reads those files with `node:fs`; the app tests import it by relative path from their `tests/support`. `api_types_match_rust_json_fixture` takes the key set from `RevisionJson`, `DigestJson` and `InclusionJson` through a `satisfies Record<keyof T, ...>` literal, so adding a type key without a fixture key fails type check and the test.
- **Bundle.** `web_bundle_verifies_offline` runs `assembleBundle` on fixtures from a seeded history with two digests, then imports `verifyBundle` from the verifier package (add it as a dev dependency of the web app by path, workspace-only).
- **Limiter.** `mapLimit` is already generic. The test calls it with `IN_FLIGHT` exported from the bundle route's helper module (move the constant to `lib/covering.ts` so the test can import it) and a counting async fn.
- **`changedFields`.** Use own-key lookup (`Object.hasOwn`) and a sorted-key stable text like `stable` in `check.ts` (copy of 8 lines into `lib/stable.ts`; the verifier must stay standalone). The nested-order and `toString` tests fail on the current `JSON.stringify` and `a[k]`.

### H12 design
- **Stored shape.** `path` keeps today's type (string or null), so old rows and every client that reads `path` are unchanged. New revisions add one key, `path_state`, one of `"no_file"`, `"outside_repo"`, `"redacted"`; it is absent when `path` is a string (state `repo`). Reader rule, in order: string `path` gives `repo`; `path_state` present and known gives that state; `path` null without `path_state` gives `redacted` (every old redacted row); a string `"[redacted]"` gives `redacted` (H12.2).
- **Domain.** `PathField` gains `NoFile` and `OutsideRepo`. `redact_path` returns `OutsideRepo` for a path that resolves outside the repo or through a symlink out, and `Redacted` for secret names, as today. `line.rs` accepts an optional journal-line key `path_state` and maps a missing or null path with no state to `NoFile`; `"[redacted]"` stays `Redacted`.
- **Writer.** `action_data` adds `path_state` for the three non-repo states.
- **Web.** `translateAction` returns `pathKind` from `path_state` and the old rules; `pathLabel` already holds the three label texts.
- **Flagged.** This adds a key to the data of new action revisions only. No Vector holds Agent Witness data (checked), and no stored revision changes. The `design.md` "Document shapes" tests for `action_data` change. "Kept only as a hash" refers to `args_hash` and `result_hash` already stored; no path hash is added (a hash of a short path can be guessed).

### H13 design
- **Zones.** `apps/agent-witness/web/next.config.ts` sets `basePath: "/witness"`; `apps/invoice-trail/web/next.config.ts` sets `basePath: "/invoices"`. Each app has `src/lib/basePath.ts` exporting the same literal; a test fails if the two differ.
- **Site.** `site/web/next.config.ts` adds `rewrites()` returning `/witness/:path*` and `/invoices/:path*` pointing at `${origin}/witness/:path*` and `${origin}/invoices/:path*`. Origins come from `NEXT_PUBLIC_AGENT_WITNESS_URL` and `NEXT_PUBLIC_INVOICE_TRAIL_URL` (names unchanged, already in `.env.example`); unset defaults are `http://localhost:3001` and `http://localhost:3002`. `/_next` of a Zone lives under its basePath, so the two rewrites carry its assets and images too.
- **What Next adds by itself:** `next/link` hrefs, `router`, `app/api` route URLs (served under the basePath).
- **What the code adds by hand** (this is the work): `next/image` `src` (`ArtImage` prefixes `BASE_PATH`; the Site uses none); `metadata.icons` hrefs in each `layout.tsx`; every `fetch("/api/...")` (`sandbox/client.ts`, `LazyProof.tsx`, `webFetch.ts`); plain `<a href>` in Kit `SiteHeader` and `Button href`.
- **Header links.** `SiteHeader` receives `nav` from each app; apps pass `/`, `/witness`, `/invoices` (same-site), and the Site cards link the same paths instead of the env origins.
- **Test.** `every_href_stays_inside_base_path` renders each app's layout, header and home with `renderToStaticMarkup`, collects `href` and `src`, and checks the prefix rule. A `fetch` stub test checks the three fetch callers send the prefixed path.
- **Existing route clash.** Invoice Trail already has a segment `app/invoices/[id]`, so a detail page is `/invoices/invoices/<id>`. See Risks.

### H21 design
H17 was already taken, so website polish is H21. All work is Kit CSS plus each app's layout; no Rust and no API change.
- **Header flush (H21.1, H21.2).** Today `.kk-root` in `css/base.ts` has `padding:var(--space-4)`, which puts the header at top 16, left 16 and 1408 px wide at 1440 px. Remove the padding from `.kk-root`. Add one Kit class (for example `.kk-main`) with the page padding and apply it to each app's `main`. `.kk-header` in `css/header.ts` keeps `position:sticky;top:0`, gets no margin, `left`, `right` or `inset`, and its `border-bottom` then runs edge to edge. Its own inner padding stays.
- **Rhythm (H21.3 to H21.5).** Section gaps for hero, record, proof, tamper and cards come only from Space_Tokens. `.kk-section` in `css/layout.ts` already does; `.kk-card` in `css/shapes.ts` uses a literal `padding:16px 18px` and must change. The header-to-hero gap is the hero's top spacing: a token worth at least 32 px by default and a token or `calc` sum worth at least 64 px from `@media (min-width:900px)` (the breakpoint `layout.ts` already uses). If the token scale has no value that reaches 64 px, stop and tell the user before adding a token.
- **Theme switch (H21.7, H21.8).** The unselected rule `.kk-root .kk-chip[aria-pressed="false"]` sets `border-style:dashed` over a blue border. The change is scoped to `.kk-theme-switch .kk-chip[aria-pressed="false"]`: `border:2px solid var(--color-text)` and the plain surface background. The selected chip keeps the amber fill. Other chips are not changed.
- **Test seams.** Stylesheet tests import the Kit CSS strings (`baseCss`, `headerCss`, `layoutCss`, `shapesCss`) and read rules with `ruleBody(css, selector)` (H15.10; the helper moves to `tests/support`). Token pixel values come from `tokens.ts` (`space`), so the minimum-gap tests resolve `var(--space-N)` to a number and compare. The app tests render the layout with `renderToStaticMarkup` and check that the header is a direct child of the root and that `main` carries the content class. No browser test; the user reviews screenshots afterwards.
- **Flagged.** An existing shapes test may assert the dashed unselected look; it is updated in the same task (14.3).

### H16 design
`scripts/test-all.sh` (bash, `set -euo pipefail`, under 80 lines), in this order:
1. `docker info` check; on failure print one line and `exit 1` (H16.5).
2. `export KYRBEIS_PG_PASSWORD=$(openssl rand -hex 16)`; `docker compose -f skeleton/docker-compose.yml up -d --wait postgres` (compose already reads the variable; the file's fallback is unused). `trap 'docker compose ... down -v' EXIT` is set before `up`.
3. Create `sandbox_tamper` with a second random password, through `docker compose exec -T postgres psql -U kyrbeis -v pw=... -v ON_ERROR_STOP=1`, password passed in the environment of the exec and never echoed (same statement as `ci.yml`).
4. Export `DATABASE_URL`, `KYRBEIS_SANDBOX_DATABASE_URL` (host `127.0.0.1`, port `5433`, built from the variables), `KYRBEIS_REQUIRE_DB=1`.
5. `cargo nextest run --workspace`, then `pnpm -r test`; the script keeps the first non-zero code and returns it. The `trap` runs on exit.
`package.json` gets `"test:all": "bash scripts/test-all.sh"`. `ci.yml` gains `pnpm lint` (H1.5) and `KYRBEIS_REQUIRE_DB: 1` (H8.2); the script mirrors its steps. The shell test is a Node test in `scripts/test-all.test.mjs`, run by a root `vitest` project or `node --test`; it greps the script text (no Docker). The URLs are built at run time, so no URL with a password is stored (`security.md`).

## Data Models
- `Config.trusted_proxy: bool`; `HttpConfig.trusted_proxy: bool`.
- `PathField { Repo(String), NoFile, OutsideRepo, Redacted }`; stored as `path` plus optional `path_state`.
- Vectors: two optional fields on new entries only (`only`, and a `group` label); old entries untouched.
- Fixtures: `skeleton/fixtures/api/*.json`, one file per route, plus the existing `skeleton/vectors`.
- Bundle (only if the user picks option 1): `newest_version`, `newest_seq`, both integers.

## Correctness Properties
*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

The properties are the ones the requirements already name, so no separate prework table is kept. Each runs at least 256 cases and names its requirement id in a `// proves` comment. Numbers below are H ids without the letter (3.1 is H3.1).

### Property 1: Proof verifiers reject a flipped path hash
For any tree sizes up to 64 and any one flipped path hash, `verifyInclusion` and `verifyConsistency` return false.

**Validates: Requirements 3.1, 3.2**

### Property 2: The Verifier never throws
For any JSON replacing `revisions`, `inclusion.path` or `digest`, `verifyBundle` returns without throwing and with `ok` false.

**Validates: Requirements 4.2**

### Property 3: Client address follows the trust setting
For any header value, trust setting and socket address, `client_ip` equals the oracle.

**Validates: Requirements 5.1, 5.2**

### Property 4: Canonical output is ordered and clean
For any preimage, canonical output holds no raw byte below 0x20 and orders keys by UTF-16.

**Validates: Requirements 10.6**

### Property 5: `changedFields` ignores key order and missing keys
For any two data objects, `changedFields` is unchanged by nested key order and treats a missing key as null.

**Validates: Requirements 11.5**

## Error Handling
- A missing Db_Test URL panics under Require_Db_Mode and skips with a notice otherwise (H8.1).
- The Verifier returns `{ ok: false, bundleErrors }` for any bad input; it never throws (H4.2).
- `KYRBEIS_TRUSTED_PROXY` with any value but `1` means not trusted; no startup error.
- Unknown `path_state` text reads as `redacted`, the safe label, and the web shows no raw value.
- `test-all.sh` prints names of variables only, never values.
- A blocked write permission or an API change that breaks a client stops the work (H18.5, H19.2).

## Testing Strategy
- Property tests: Rust uses `proptest` (256 cases, regressions in `tests/regressions/`); TypeScript uses `fast-check` (already a dev dependency of the verifier; add to `skeleton/packages/hash` if absent, as a dev dependency only).
- Example tests for the rest; source-scan tests for H6, H9.2, H17. Each scan has a negative case so it can fail.
- Per task: write the test, run the narrowest target (`cargo nextest run -p <crate> --test it <module>::` or `pnpm --filter <pkg> test <file>`), record the failing line, change code, run again. Db_Tests run only through `pnpm test:all`.
- UI rendering (H13 to H15) uses static markup and jsdom checks, no property tests.
- Final checks follow H20.3; the mutation spot check is a list of one-line edits made by hand and reverted, logged in the report.

## Risks and open points
1. **H2 resolved.** The user chose options 1 and 2 above (Bundle claim now, additive head route). Tasks 4.3 to 4.5 are done.
2. **H18.2 versus pin tests.** H3, H4, H6, H7 and part of H8 pass on current code. The user accepted the reading that the mutation run is the failing-first run for PIN tasks.
3. **H19.5 and `vectors.json`.** It will exceed 280 lines. The user accepted that `vectors.json` (generated data) is exempt from the line limit; source files keep it.
4. **Invoice Trail path.** `basePath: "/invoices"` plus segment `invoices/[id]` gives `/invoices/invoices/<id>`. Option: rename the segment to `/invoices/i/<id>`; not done unless the user asks.
5. **H19.7.** The bundle route calls one inclusion proof per revision, with 8 in flight. The API has no batch proof route; adding one is an additive change and is outside this spec unless the user asks.
6. **H12 data shape.** New `path_state` key on new revisions (see H12 design). No vector changes, no old row changes; the user should confirm this reads as acceptable under H19.2.
7. **`InvalidString`** exists only in TypeScript, so one reject vector is TypeScript-only (`only: "ts"`).
8. **Ports 5433** must be free for `test-all.sh`; the script fails with a clear message if Docker cannot bind it.
9. **Biome 2.6.6** must exist on npm; the first Biome task checks the version before anything else, and stops if it does not.
