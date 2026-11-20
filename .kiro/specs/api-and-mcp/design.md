# Design Document

## Overview

`kyrbeis-api` is an Axum lib + bin and the only composition root. `kyrbeis-mcp` is an `rmcp` stdio bin that talks to the API over HTTP. Both are new crates picked up by the `skeleton/crates/*` glob (API-1.1). Nothing existing changes.

Code findings that shape the design:

| Finding | Consequence |
|---|---|
| Ports (`JournalStore`, `DigestStore`, `AnchorStore`, `Mirror`, ...) use `async fn` in traits (`#![allow(async_fn_in_trait)]`); their futures are not provably `Send` in generic code. | Axum handlers and `tokio::spawn` cannot be generic over ports. See D1. |
| No port lists ledgers, yet LOOP-1 needs "each ledger". | New local `Catalog` port. See D2. |
| Verification and anchoring types have no `Serialize`. | JSON mapping lives in `json/`. |
| No system clock implements `kyrbeis_ledger::Clock`; only `MemoryClock` (counter) and `ManualClock` (epoch). | New `SystemClock` in `kyrbeis-api`. No `IdGenerator` for production either: `UuidIds`. |
| Root `Cargo.toml` has no `[workspace.dependencies]`; every crate pins its own versions. | Per-crate versions. See Dependencies. |

## Architecture

```mermaid
flowchart LR
  C[Console / apps] -->|HTTP| R[Router]
  M[kyrbeis-mcp tools] -->|Api_Client, HTTP| R
  R --> B[dyn Backend]
  L[Digest loop / Anchor loop] --> B
  B --> H[Existing handlers]
  H --> P[(Ports: pg or memory)]
  Compose[compose.rs] -.builds.-> B
```

### Decisions

- **D1. Object-safe `Backend` at the HTTP edge.** `Backend` methods return `Pin<Box<dyn Future + Send + '_>>`. A macro `impl_backend!(Wiring)` expands the implementation for one concrete wiring struct, so `Send` is checked on concrete types, not generics. Wirings: `MemoryWiring` (tests) and `PgWiring` (`compose.rs`). Router and loops take `Arc<dyn Backend>`.
- **D2. `Catalog` port** (`ledger_ids() -> Vec<LedgerId>`), defined in `kyrbeis-api`. Memory: registry filled by `create_ledger`. Postgres: `SELECT id FROM ledgers` in `catalog_pg.rs`, constructed only in Compose. `kyrbeis-pg` cannot change, so this adapter is local; moving it into `kyrbeis-pg` is a follow-up.
- **D3. One route table** drives router, OpenAPI and tests (API-6).
- **D4.** A route parses, calls one `Backend` method and maps the result (API-1.5).

## Components and Interfaces

### Crate layout (every file at most 280 lines, API-1.4)

| File | Responsibility |
|---|---|
| `kyrbeis-api/src/lib.rs` | module list, re-exports |
| `main.rs` | load config, `compose::build`, spawn loops, serve |
| `compose.rs` | **only** adapter construction (API-1.2, CFG-1) |
| `config.rs` | `Config::from_lookup(impl Fn(&str)->Option<String>)`, manual `Debug` that redacts (CFG-1.5) |
| `backend.rs` | `Backend` trait, request/response structs |
| `backend_macro.rs` | `impl_backend!` |
| `memory_wiring.rs` | `MemoryWiring`, builds from memory adapters |
| `catalog.rs`, `catalog_pg.rs` | D2 |
| `clock.rs`, `ids.rs` | `SystemClock`, `UuidIds`, `LoopClock` |
| `routes/{mod,table,ledgers,blocks,documents,digests,proofs,verify,health}.rs` | route handlers; `table.rs` is the route table |
| `http/{state,auth,body,cors,error}.rs` | `AppState`, middleware, extractor, error mapping |
| `json/{revision,digest,proof,report,anchor}.rs` | domain to JSON |
| `openapi.rs` | document built from the route table |
| `loops/{due,digest,anchor,mirror_sync,runner}.rs` | LOOP-1..3 |

`kyrbeis-mcp/src`: `main.rs`, `config.rs`, `client.rs`, `tools.rs`.

### Handlers and ports per route (all existing, exact names)

| Route | Existing code called | Ports used |
|---|---|---|
| `POST /ledgers` (API-2.1) | `create_ledger(&J,&I,CreateLedger{name})` -> `LedgerId` | `JournalStore`, `IdGenerator` |
| `POST .../tables` | `create_table(&J,CreateTable{ledger,name})` | `JournalStore` |
| `POST .../blocks` | `commit_block(&J,CommitBlock{ledger,writes:Vec<DocumentWrite>})` -> `BlockHeight` | `JournalStore` |
| `POST .../digests` (LOOP-1.3) | `issue_digest(&J,&D,&K,&I,IssueDigest{ledger})` -> `DigestId` | `JournalStore`, `DigestStore`, `Clock`, `IdGenerator` |
| `GET .../documents/{t}/{id}` | `get_document(&J,&LedgerId,&TableName,&DocumentId)` -> `Option<RevisionRecord>` | `JournalStore` |
| `GET .../history` | `get_history(...)` -> `Vec<RevisionRecord>` | `JournalStore` |
| `GET .../digests` | `DigestStore::list(&LedgerId)` | `DigestStore` |
| `GET .../proofs/inclusion?seq=&digest=` | `prove_inclusion(&J,&D,&L,seq,&DigestId)` -> `(InclusionProof, Hash)` | `JournalStore`, `DigestStore` |
| `GET .../proofs/consistency?from=&to=` | `prove_consistency(&J,&D,&L,&old,&new)`; `from` and `to` are digest ids | same |
| `GET .../anchors/{digest_id}` | `AnchorStore::get(&DigestId)` -> `Option<Anchor>`; `None` is 404 | `AnchorStore` |
| `GET .../verify` | `JournalStore::load_tip` (404 if unknown), then `verify_ledger(&ReadJournal(&j),&ReadDigests(&d),&ReadAnchors(&a),&ReadMirror(&m),&ReadHeaders(&h),&clock,&ledger,&VerifyConfig::default())` -> `Report` | all five |

`RevisionMeta.at` comes from `Clock::now()` in the Backend, not the request. A write body is `{table, document_id, expected_version?, op:"put"|"delete", data?, actor, reason?}`, mapped to `DocumentWrite{table,document_id,expected_version:Option<Version>,op:WriteOp,meta:RevisionMeta}` (API-2.3). Report JSON carries `findings` (variant name plus fields; `RevisionAltered` names `seq`, `table`, `document_id`, `version`), `incomplete`, `truncated`, `clean`, `complete`. Hashes are lowercase hex.

### Production wiring (Compose only)

| Role | Type |
|---|---|
| Pool | `kyrbeis_pg::connect()` then `migrate(&pool)` |
| Stores | `PgJournalStore::new`, `PgDigestStore::new`, `PgAnchorStore::new`, `PgAnchorOutbox::new` (pool clones) |
| Calendar | `kyrbeis_ots::client::CalendarClient::with_defaults(timeout, max)` (`http`) |
| Headers | `DualSourceHeaders::new(EsploraSource::new(url_a,..)?, EsploraSource::new(url_b,..)?)`; defaults from `EsploraSource::defaults`, overridden by the two env URLs (CFG-1.2). `DualSourceHeaders` reports source disagreement. |
| Mirror | `DirMirror::new(dir)` when `KYRBEIS_MIRROR_DIR`; `GitMirror::new(GitConfig, timeout, max)` when `KYRBEIS_MIRROR_REPO` (needs token, else refuse start, CFG-1.3) |
| Worker | `AnchorWorker::new(store, outbox, calendar, headers, SystemClock, WorkerConfig{budget, poll_limit})` |

The mirror is an enum `AnyMirror{Dir,Git}` implementing `Mirror` in `compose.rs`, so `PgWiring` is concrete.

### Router and AppState

```rust
pub struct AppState { backend: Arc<dyn Backend>, token: Option<Token> }   // Token: sha256 digest, redacted Debug
pub fn router(backend: Arc<dyn Backend>, cfg: &HttpConfig) -> Router;      // HttpConfig { token, cors_origins }
```

Tests call `router(Arc::new(MemoryWiring::new()), &cfg)` via `tower::ServiceExt::oneshot` (NFR-1.3).

### Route table and OpenAPI (API-6)

```rust
pub struct RouteDef { method: Method, path: &'static str, write: bool, summary: &'static str, handler: MethodRouter<AppState> }
pub fn route_table() -> Vec<RouteDef>;
```

`router()` folds the table into `Router`; `openapi::document(&table)` emits `paths` with each method; `/openapi.json` is itself a table entry. `every_route_in_openapi` iterates `route_table()`, so a route absent from the table cannot be served. The `write` flag selects the auth layer (API-4); `POST` routes must have `write: true` and `GET` routes `false` (API-1.6, checked by test).

### Middleware and extractors (order: CORS, auth, body)

- **auth.rs**: for `write` routes only. If `token` is `None` (unset or empty): 503 `write_disabled`, even with a header (API-4.4). Else read `Authorization: Bearer x`; compare `sha256(x)` with the stored digest through `subtle::ConstantTimeEq` (API-4.2); mismatch or missing: 401 `unauthorized`. Auth runs before the body is read. Token comes only from env in `config.rs` (API-4.3). Reads skip the layer (API-4.5).
- **body.rs** `JsonBody<T>` extractor: 415 `unsupported_media_type` unless `application/json`; read at most 1 MiB with `axum::body::to_bytes(body, 1_048_576)` plus an early `Content-Length` check, over limit is 413 `payload_too_large` (API-5.1/5.2); parse to `serde_json::Value`; walk it and reject any number that is not `is_i64()/is_u64()` or has magnitude of 2^53 or more with 400 `float_rejected` (API-5.3); only then `serde_json::from_value::<T>` (400 `bad_request`).
- **cors.rs**: `tower_http::cors::CorsLayer` with `AllowOrigin::list` from `KYRBEIS_CONSOLE_ORIGINS` (comma separated); empty list means no layer (API-5.4).

### Error mapping (`http/error.rs`, API-3)

`ApiError { status, code: &'static str, message: &'static str }`, rendered as `{ "error", "message" }`. Messages are fixed strings, never an inner `Display`, so no SQL, URL or path leaks (API-3.6); the `Store(String)` payload is dropped.

| Source | Status | Code |
|---|---|---|
| `UnknownLedger`, `UnknownDigest`, `JournalError::UnknownTable`, `DeleteMissing`, absent document or anchor | 404 | `unknown_ledger`, `unknown_digest`, `unknown_table`, `unknown_document`, `unknown_anchor` |
| `JournalError::VersionConflict` | 409 | `version_conflict` |
| `TableExists`, `WriteAfterDelete`, `EmptyLedger` | 409 | `table_exists`, `document_deleted`, `empty_ledger` |
| `AppError::DigestExists` (a digest at the current tree size is already stored) | 409 | `digest_exists`, message `a digest already covers this tree size` |
| `EmptyBlock`, `InvalidTableName`, `DuplicateDocumentInBlock`, `Hash(_)`, `ProofOutOfRange`, bad path or query | 400 | `empty_block`, `invalid_table_name`, `duplicate_document`, `bad_request`, `proof_out_of_range` |
| `AppError::Store`, `JournalError::Merkle`, `VerifyError::BadClock`, panics caught by `CatchPanicLayer` | 500 | `internal`, message `internal error` |
| `VerifyError::Port(e)` | as `e` | |

Conversions are exhaustive matches, so a new variant breaks the build.

## Loops (LOOP-1..3)

```rust
pub trait LoopClock: Send + Sync { fn now_secs(&self) -> u64; }   // SystemLoopClock, FakeLoopClock(ManualClock wrapper)
pub fn due(last: Option<u64>, now: u64, interval: u64) -> bool;  // None => true; else now - last >= interval (saturating)
```

| Function | Behaviour | Calls |
|---|---|---|
| `digest::pass(&dyn Backend)` | for each id in `Catalog::ledger_ids`, if `next_seq` of `load_tip` is greater than newest digest `tip_seq + 1` (or no digest and `next_seq > 0`), `issue_digest`; otherwise skip (LOOP-1.2) | `Backend::digest_pass() -> Vec<DigestId>` |
| `anchor::pass(&dyn Backend)` | `AnchorWorker::tick()` then `mirror_sync` (LOOP-2.1) | `Backend::anchor_pass()` |
| `mirror_sync` | per ledger: `DigestStore::list` and `Mirror::entries`; publish `MirrorEntry{ledger,digest_id,tree_size,root,issued_at,ots:None}` for digests without an entry (LOOP-2.2); for an `AnchorStore::get` that is `Confirmed{proof_bytes,..}` whose entry has `ots == None`, publish again with `ots: Some(proof_bytes)` (LOOP-2.3). Idempotence is the Mirror's (LOOP-2.4). | `Mirror`, `AnchorStore`, `DigestStore` |
| `runner::run(..)` | `loop { sleep(poll); if due {...} }` with `LoopState{last}` | |

Intervals: digest 3600 s, anchor 60 s. Tests call `step(&mut LoopState, now, interval, pass)` with a fake clock and never sleep. Isolation (LOOP-3): each pass runs in its own `tokio::spawn`; an `Err` logs `code` only, a `JoinError` (panic) is logged as `panic`; `last` still advances. The HTTP server runs in a separate task and is unaffected (`loop_error_does_not_stop_server` injects a failing `Backend` wrapper).

## MCP server (MCP-1)

- `Api_Client`: `reqwest` (rustls) with `base = KYRBEIS_API_URL` (required) and optional bearer from `KYRBEIS_API_TOKEN`. One method per route used; decodes `Error_Body` into `ToolError{code,message}` (MCP-1.3). No other fields are surfaced.
- `tools.rs` using `rmcp` macros (`#[tool_router]`, `#[tool]`, stdio transport):

| Tool | Route(s) |
|---|---|
| `record_fact{ledger,table,document_id,data,actor,reason}` | `POST .../blocks` with one `put`; token required, else tool error before any request (MCP-1.6) |
| `history{ledger,table,document_id}` | `GET .../history` |
| `verify{ledger}` | `GET .../verify`; text says clean only when `clean` is true (MCP-1.5) |
| `get_digest{ledger,digest_id?}` | `GET .../digests` (newest when no id) |
| `prove{ledger,seq,digest_id}` | `GET .../proofs/inclusion` |

- MCP tests (MCP-1.7) bind `127.0.0.1:0` with the Router over `MemoryWiring` and call the tool methods directly.

## Configuration files (CFG-1)

- `.env.example` (empty values): `DATABASE_URL`, `KYRBEIS_API_TOKEN`, `KYRBEIS_CONSOLE_ORIGINS`, `KYRBEIS_MIRROR_DIR`, `KYRBEIS_MIRROR_REPO`, `KYRBEIS_MIRROR_TOKEN`, `KYRBEIS_HEADERS_URL_A`, `KYRBEIS_HEADERS_URL_B`, `KYRBEIS_API_URL`.
- `.kiro/settings/mcp.json` (new directory): server `kyrbeis` with `command: "cargo"`, `args: ["run","-q","-p","kyrbeis-mcp"]`, `env` values `"${KYRBEIS_API_URL}"` and `"${KYRBEIS_API_TOKEN}"`. Test `config_files` checks the variable list and that every `env` value is `${VAR}`.
- Debug impls of `Config` and `Token` print `[redacted]`; a test checks (CFG-1.5).

## Dependencies

| Crate | Dependencies (per crate, none in root) |
|---|---|
| `kyrbeis-api` | path: `kyrbeis-ledger`, `-anchoring`, `-verification`, `-hash`, `-pg`, `-ots` (`http`), `-btc-headers` (`http`), `-mirror` (`http`). New: `axum 0.8`, `tokio` (`rt-multi-thread`, `macros`, `time`, `net`), `tower-http 0.6` (`cors`, `catch-panic`), `tower 0.5`, `serde`, `serde_json`, `sha2`, `subtle 2`, `uuid` (`v4`), `tracing`, `sqlx` (as `kyrbeis-pg`). Dev: `proptest = "1.0"`, `tempfile`, `http-body-util`. |
| `kyrbeis-mcp` | `rmcp` (server, macros, transport-io), `reqwest 0.12` (rustls, json), `tokio`, `serde`, `serde_json`, `schemars`. Dev: `kyrbeis-api`. |

`Cargo.lock` already holds `tower`, `tower-http`, `subtle`, `reqwest`, `tokio`, `tracing`; `axum` and `rmcp` are new, so the lock file changes. **No root `Cargo.toml` edit is required.** 

## Data Models

No new tables. DTOs are `serde` structs in `json/`; `superseded` is "not the last revision of the history" (API-2.5).

## Correctness Properties

*A property is a behavior that holds across all valid executions of a system; it bridges requirements and machine-verifiable guarantees.*

All property tests: `proptest` with `ProptestConfig{cases: 256, failure_persistence: tests/regressions/}`, each naming its id in a `// proves X` comment.

### Property 1: Error bodies are safe
For any `AppError`, `JournalError` or `VerifyError` value (including `Store(s)` with arbitrary `s` containing SQL keywords, URLs and paths), the rendered body has `error` from the fixed code set, a message of at most 200 chars, and contains none of `s`. **Validates: API-3.1, API-3.5, API-3.6**

### Property 2: Floats never reach the journal
For any JSON body in which at least one number is a non-integer or has magnitude 2^53 or more, a write route returns 400 `float_rejected` and the store's write count is unchanged. **Validates: API-5.3**

### Property 3: Write authorization
For any configured token (possibly unset or empty) and any presented header (absent, malformed, any string), a write request succeeds only when the token is non-empty and the header equals it; unset or empty always gives 503; otherwise 401; the store write count is unchanged on any refusal. **Validates: API-4.1, API-4.2, API-4.4**

### Property 4: Loop scheduling
For any `last`, `now`, `interval`: `due` is true iff `last` is `None` or `now - last >= interval`; and for any advance sequence on the fake clock, the number of passes equals the number of elapsed intervals. **Validates: LOOP-1.1, LOOP-2.1**

### Property 5: Digest pass is idempotent without writes
For any sequence of ledgers and block commits, a digest pass issues exactly one digest per ledger with revisions after its newest digest; an immediate second pass issues none. **Validates: LOOP-1.1, LOOP-1.2**

### Property 6: History keeps superseded revisions
For any sequence of n >= 1 puts to one document, the history route returns n revisions in version order, all but the last marked superseded. **Validates: API-2.5**

### Property 7: Served inclusion proofs verify
For any ledger content and any `seq` below the digest `tree_size`, the proof from the route verifies with `kyrbeis_hash` against the digest root; `seq` at or above `tree_size` returns 400. **Validates: API-2.6**

### Property 8: Mirror sync is idempotent and monotonic
For any set of digests and anchor states, running `mirror_sync` once or several times yields the same Mirror entries; an entry never loses its `ots` bytes. **Validates: LOOP-2.2, LOOP-2.3, LOOP-2.4**

## Error Handling

- Port failure: 500 `internal` (API-3.5). Loop failure: log code, continue (LOOP-3). Bad mirror config: `Config::from_lookup` returns `ConfigError` naming the variable (not its value) and `main` exits non-zero (CFG-1.3).

## Testing Strategy

Property-based testing applies to the pure and in-memory logic above (Properties 1 to 8). Routing, CORS, config files, OpenAPI, MCP and Postgres use example tests. Run `cargo nextest` (NFR-1); `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` must pass. Test-first order per testing rules.

| File (`kyrbeis-api/tests/`) | Tests (requirement) |
|---|---|
| `routes_flow.rs` | `post_block_then_get_history`, `history_shows_superseded_versions`, `inclusion_proof_verifies_with_kyrbeis_hash` (API-2) |
| `errors.rs` | status per mapping row; `error_body_has_no_sql` (API-3) |
| `auth.rs` | `write_without_token_is_401`, `write_when_token_unset_is_refused`; reads public (API-4) |
| `limits.rs` | `body_cap`, 415, `floats_rejected`, CORS (API-5) |
| `openapi.rs` | `every_route_in_openapi`, method per table row, POST/GET flags (API-1.6, API-6) |
| `loops.rs` | `hourly_digest_loop_issues_one_digest_per_ledger_with_new_revisions`, `idle_ledger_gets_no_digest`, `anchor_loop_publishes_digest_then_adds_proof_on_confirm` (Fixtures, `MemoryCalendar`, `MemoryHeaders`, `MemoryMirror`), `loop_error_does_not_stop_server` |
| `config.rs` | defaults, refusal cases, redaction, `.env.example` and `mcp.json` (CFG-1) |
| `pg_flow.rs` | skipped without `DATABASE_URL`: history flow on `kyrbeis-pg`; `verify_names_altered_revision_over_postgres` (PG-1) |
| `properties.rs` | Properties 1 to 8 |
| `support/tamper.rs` | copy of the `kyrbeis-verification` test helper (not importable) |
| `regressions/` | proptest seed files |

`kyrbeis-mcp/tests/tools.rs`: `mcp_record_fact_then_verify`, `mcp_verify_reports_clean`, `mcp_record_fact_without_token_fails` (MCP-1.4 to 1.6). The Postgres test uses its own ledger, UUID document ids, no table locks, and purges afterwards (PG-1.3, PG-1.4, NFR-1.2). A layering test greps for adapter use outside `compose.rs`/`memory_wiring.rs` and in `kyrbeis-mcp`; a line-count test enforces 280 lines (API-1.2 to 1.4).

## Open Points

1. D1 needs port futures to be `Send` for concrete types; the first spike confirms it.
2. D2 puts one read-only SQL adapter in `kyrbeis-api`; a list method in `kyrbeis-pg` is the cleaner follow-up.
3. `MemoryWiring` does not copy digests into `MemoryAnchorOutbox`; the anchor-loop test calls `push` itself (Postgres does it inside `DigestStore::save`).
