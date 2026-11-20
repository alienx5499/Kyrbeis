# Design Document

## Overview

`POST /sandbox` writes a fixed Demo_Ledger into the Sandbox_Schema through the normal hashing path, lets the Tamper_Role change one Revision with one constant `UPDATE`, and returns the new id. The existing read routes and `GET verify` serve `sandbox-` ids from that schema. Rules live in `requirements.md`; this file says how.

Findings that shape the design:

| Finding | Consequence |
|---|---|
| Every `kyrbeis-pg` query uses unqualified table names. | A pool whose sessions run `SET search_path TO sandbox` reuses `PgJournalStore` and `PgDigestStore` unchanged (S1.5). With no other schema on the path, a stray `outbox` write fails closed (S5). |
| `commit_block`, `create_table` and `issue_digest` always hand events to the store, and the stores insert them into `outbox`. | Thin wrappers pass an empty event slice (S5.1). |
| The preimage contains the ledger id and `seq`, so bytes cannot be copied from a template. | The Demo_Ledger is a list of writes, not stored rows (S1.5). |
| Verification reports `AnchorMissing` once a digest is older than the 6 h Window. | The sandbox verify query uses `window_secs: u64::MAX` (S3.1, S5). |
| `tests/layering.rs` allows `kyrbeis_pg` and `sqlx` only in `compose.rs`, and `PgWiring` only there. | Concrete sandbox types are declared in `compose.rs` and given their methods by a macro, the pattern of `impl_backend!` (D1 of api-and-mcp). |

## Architecture

```mermaid
flowchart LR
  V[Visitor] -->|POST /sandbox, GET sandbox-x| R[RoutedBackend]
  L[purge loop] --> R
  R -->|real id| PW[PgWiring]
  R -->|sandbox- id| SP[PgSandbox]
  SP --> SS[(schema sandbox, app-role pool)]
  SP -->|Tamper_Update| TP[(tamper pool)]
```

Decisions:
- **D1. `RoutedBackend`** (`Arc<dyn Backend>` for the real side, `Arc<dyn SandboxPart>` for the sandbox side) implements `Backend`. Write methods and passes go to the real side. Read methods go to the sandbox side for ids starting `sandbox-`, so a sandbox id never reaches the real stores, mirror or anchors (S3.2, S3.3). Real ids are UUIDs, so the prefix cannot collide. `get_anchor` answers `None` for those ids. When the Sandbox_Url is unset, `compose::build` returns `PgWiring` unwrapped (S8.3).
- **D2. Three new defaulted `Backend` methods**: `sandbox_enabled` (`false`), `create_sandbox` (`SandboxError::Disabled`) and `purge_sandboxes` (`Ok(())`). `MemoryWiring`, test fakes and `impl_backend!` stay unchanged.
- **D3.** The app-role pool writes the sandbox; the Tamper_Role only runs the `UPDATE`.

## Components and Interfaces

### Module layout (each file at most 280 lines)

New crate `kyrbeis-sandbox` depends on `kyrbeis-ledger` and `kyrbeis-verification` only.

| File | Layer | Responsibility |
|---|---|---|
| **`kyrbeis-sandbox/src`** | | |
| `domain/demo.rs` | core | Demo_Ledger: `TABLE`, `blocks(at) -> Vec<Vec<DocumentWrite>>`, `TAMPER_SEQ`, `ORIGINAL_AMOUNT`, `TAMPERED_AMOUNT` |
| `domain/notice.rs` | core | `NOTICE`, `ID_PREFIX = "sandbox-"`, `TTL_SECS = 86_400`, `PURGE_BATCH = 100`, `PURGE_INTERVAL_SECS = 3600` |
| `domain/rate_limit.rs` | core | `RateLimiter::admit(&mut self, ip, now_secs) -> bool` (S6) |
| `domain/error.rs` | core | `SandboxError { Disabled, Store, TamperMismatch }` |
| `app/ports.rs` | app | `SandboxRegistry`, `Tamperer`, `SandboxClock` |
| `app/create.rs` | app | `create_sandbox` (command, returns `LedgerId`) |
| `app/purge.rs` | app | `purge_expired_sandboxes` (command, returns `()`) |
| `app/verify.rs`, `absent.rs` | app | `verify_sandbox` (query); `Absent` implements `AnchorRead`, `MirrorRead`, `HeaderRead` with empty answers |
| `app/memory.rs` | app | `MemorySandboxRegistry` (Property 3) |
| **`kyrbeis-pg/src`** | adapter | |
| `../migrations/0003_sandbox.sql` | | schema, role, grants |
| `sandbox/mod.rs` | | `connect_sandbox_schema()` (reads `DATABASE_URL`, `after_connect` runs `SET search_path TO sandbox`, 4 connections), `connect_url(url)` (lazy pool, 2 connections) |
| `sandbox/journal.rs` | | `SandboxJournal`, `SandboxDigests`: wrap the stores and pass `&[]` as events |
| `sandbox/registry.rs` | | `PgSandboxRegistry` (`record`, `expired`, `delete`) |
| `sandbox/tamper.rs` | | `PgTamperer`, `TAMPER_SQL` |
| **`kyrbeis-api/src`** | wiring | |
| `sandbox.rs` | | `POST /sandbox` handler, `SandboxGate`, `client_ip` |
| `sandbox_part.rs` | | `SandboxPart` trait (boxed futures): `create`, `purge`, `get_document`, `get_history`, `list_digests`, `prove_inclusion`, `prove_consistency`, `verify` |
| `sandbox_macro.rs` | | `impl_sandbox_part!(Wiring)`; fields `journal`, `digests`, `registry`, `tamper`, `clock`, `ids` |
| `sandbox_routed.rs` | | `RoutedBackend` |
| `loops/purge.rs`, `loops/runner.rs` | | `purge_job`, third loop in `spawn_loops` |
| `compose.rs`, `config.rs`, `clock.rs`, `http/{error,state}.rs`, `routes/table.rs`, `router.rs`, `main.rs` | | small edits below |

`kyrbeis-pg` depends on `kyrbeis-sandbox` for the port traits (adapters depend inward); `kyrbeis-sandbox` names no adapter (NFR-1.1).

### Ports and commands (`kyrbeis-sandbox/src/app`)

```rust
pub trait SandboxClock: kyrbeis_ledger::Clock { fn now_secs(&self) -> u64; }
pub trait SandboxRegistry {
    async fn record(&self, l: &LedgerId, created_secs: u64) -> Result<(), SandboxError>;
    async fn expired(&self, created_before: u64, limit: u32) -> Result<Vec<LedgerId>, SandboxError>;
    async fn delete(&self, l: &LedgerId) -> Result<(), SandboxError>; // all tables
}
pub trait Tamperer { async fn alter_demo_revision(&self, l: &LedgerId) -> Result<u64, SandboxError>; } // rows
```

`create_sandbox<J, D, I, K, R, T>(journal, digests, ids, clock, registry, tamper) -> Result<LedgerId, SandboxError>`:
1. Take the id from `SandboxIds(ids)`, which prefixes `sandbox-` to the generator's UUID.
2. `registry.record(id, clock.now_secs())` first, so a crash leaves a row the purge removes (no foreign key).
3. `kyrbeis_ledger::create_ledger`, `create_table(TABLE)`, one `commit_block` per entry of `demo::blocks(&clock.now())`, then `issue_digest`. This is the normal hashing path.
4. `tamper.alter_demo_revision(id)`. If it returns anything but 1, call `registry.delete(id)` and return `TamperMismatch` (S2.5).
5. On any earlier error, `registry.delete(id)` is tried and the error returned; a failed delete is left for the purge.

`purge_expired_sandboxes(registry, clock)`: `cutoff = now_secs.saturating_sub(TTL_SECS)`; `registry.expired(cutoff, PURGE_BATCH)` returns ledgers with `created_at_secs < cutoff`, oldest first; each is deleted. Every delete is tried and the first error is returned (S7.1..S7.3).

`verify_sandbox`: `load_tip` first (absent gives `UnknownLedger`), then `verify_ledger` with `ReadJournal`, `ReadDigests`, `Absent` ×3 and `VerifyConfig { window_secs: u64::MAX }`. It reads no real table (S3.3).

### Demo_Ledger and Tamper_Update (S2.4)

Table `payments`. The rows are real payments from Bristol City Council's "Spend over £500" data for October 2026 (Open Government Licence v3.0). Block 0 holds eleven payment `put`s (seq 0..10, documents `a1` to `ab`); block 1 holds one `put` (seq 11, document `ac`): the council's published reversal of the 3Gs Uk Ltd payment (`ab`), with the same transaction number 31317014 and amount `"-1533675"`. Actor `demo`, reason `demo data`, document ids `00000000-0000-4000-8000-0000000000a1` to `ac`. Data are `{"amount": "<pence string>", "date": "<pay date>", "party": "<supplier>", "transaction": "<number>"}`. `a2` at seq 1 (Royal Mail Group Ltd) carries `"409486"`.

```sql
UPDATE sandbox.revisions
SET canonical_bytes = convert_to(replace(convert_from(canonical_bytes, 'UTF8'),
        '"amount":"409486"', '"amount":"9409486"'), 'UTF8')
WHERE ledger_id = $1 AND seq = 1
  AND position('"amount":"409486"' IN convert_from(canonical_bytes, 'UTF8')) > 0
```

- **Column:** `canonical_bytes`. **Field:** `data.amount` of the Revision at `seq` 1 (document `a2`, version 0), in RFC 8785 text, which has no spaces. **New value:** `"9409486"`. `leaf_hash` is untouched.
- `$1` is the only bind, the id the service just created; no request input reaches the SQL. The `position` guard makes a no-match return 0 rows.
- Verification then reports `revision_altered` for seq 1, `payments`, document `a2`, version 0, and a `digest_mismatch`.
- `TAMPER_SQL` is a literal `const`. A unit test checks that it contains `ORIGINAL_AMOUNT` and `TAMPERED_AMOUNT`.

### Migration `0003_sandbox.sql` (S4, S5.3)

- `CREATE SCHEMA IF NOT EXISTS sandbox`; `CREATE TABLE IF NOT EXISTS` for `ledgers`, `tables`, `blocks`, `revisions`, `digests` with the 0001 columns and constraints, every `REFERENCES` written `sandbox.<table>`. No triggers, no `outbox`, no `anchors`. Plus `sandbox.sandboxes(ledger_id text PRIMARY KEY, created_at_secs bigint NOT NULL)` with an index on `created_at_secs`.
- Role: a `DO` block creates `sandbox_tamper LOGIN` only if `pg_roles` lacks it (roles are cluster-wide). Then `ALTER ROLE sandbox_tamper NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS`. No password in the file.
- Grants: `REVOKE ALL` on schema `public` from `PUBLIC` (then `GRANT ALL` to `CURRENT_USER`), and on all its tables and sequences from `PUBLIC` and the role. `REVOKE ALL ON SCHEMA sandbox FROM PUBLIC`; grant the role `USAGE` on `sandbox`, `SELECT` and `UPDATE (canonical_bytes)` on `sandbox.revisions`. Nothing else.
- Safe twice: `sqlx` records the version and each statement is idempotent. 0001 and 0002 are untouched.
- **Login password (not in the file):** local, once: run the migration (`cargo test -p kyrbeis-pg --test migration`), feed `ALTER ROLE sandbox_tamper PASSWORD :'pw'` to `psql -v pw="$(openssl rand -hex 16)"` on stdin, and put the URL in the gitignored `.env`. Neon: set it in the console. CI: below. Documented in `docs/sandbox-setup.md`.

### API wiring

- **Gate** (`sandbox.rs`): `SandboxGate { limiter: Mutex<RateLimiter>, clock: Arc<dyn LoopClock> }` in `AppState`. `router(backend, cfg)` keeps its signature and calls `router_with_clock` with `SystemLoopClock`; existing tests compile unchanged.
- **Handler:** takes `HeaderMap` and `Option<ConnectInfo<SocketAddr>>`, no body (S1.4). Order: `sandbox_enabled()` gives the 503 before anything is counted (S6.5); then `admit`; then `create_sandbox`; then `Json({ sandbox_ledger_id, notice })` with 200. If axum 0.8 rejects `Option<ConnectInfo<_>>`, the handler reads the request extensions.
- **Route:** a `public_post("/sandbox", ...)` entry in `routes/table.rs` has `write: false`, so the token layer is skipped. `tests/openapi.rs` `EXPECTED` gains one entry.
- **Client IP (S6.3):** `True-Client-IP`. Render's documentation names no client IP header. A [Render feedback thread](https://feedback.render.com/features/p/send-the-correct-x-forwarded-for) reports that Render only appends to `X-Forwarded-For` (spoofable) and that `True-Client-IP` is added upstream, and a [captured request on Render](https://github.com/arcjet/arcjet-js/issues/3899) shows it carrying the visitor address. `client_ip(headers, socket) -> IpAddr`: parse `True-Client-IP`; if absent or unparsable use the socket address; if neither exists (in-process tests) use `0.0.0.0`. `X-Forwarded-For` is never read. `main.rs` serves with `into_make_service_with_connect_info::<SocketAddr>()`.
- **Limiter bound (S6.4):** `HashMap<IpAddr, VecDeque<u64>>`, at most 5 timestamps per key, window 3600 s (a hit at age exactly 3600 no longer counts). IPv6 keys are masked to /64. Each `admit` prunes its own key; a new key at `MAX_KEYS = 10_000` first sweeps all keys and, if still full, is refused. Rejected requests are not recorded.
- **Config:** `Config.sandbox_database_url: Option<String>` through the existing empty-is-unset filter; `Debug` prints `[redacted]`. `.env.example` gains `KYRBEIS_SANDBOX_DATABASE_URL=`, `VARS` in `tests/config.rs` gains the name, and the redaction test gains a sentinel (S8).
- **compose.rs** (165 lines now, about 215 after): `build` returns `Arc<dyn Backend>`. With a Sandbox_Url it builds `connect_sandbox_schema()`, a lazy `connect_url(url)` pool, `struct PgSandbox { journal, digests, registry, tamper, clock, ids }`, `impl_sandbox_part!(PgSandbox)`, and wraps `PgWiring` in `RoutedBackend`. A wrong Sandbox_Url password shows as `internal` on `POST /sandbox` only; startup is unaffected.
- **Clock:** `SystemClock` and a new `FakeSandboxClock` (wraps `FakeLoopClock`) implement `SandboxClock`.
- **Cleanup task (S7):** `runner.rs` re-exports `PURGE_INTERVAL_SECS` (3600) from `domain/notice.rs` and `purge_job(&backend)` calling `backend.purge_sandboxes()`. `spawn_loops` starts it as a third task through the same `run`/`step`, so a failure logs the error code and a panic logs `panic`, and the schedule advances either way (S7.4). Unconfigured, each pass is a no-op.
- **`deploy.md`:** `SANDBOX_DATABASE_URL` becomes `KYRBEIS_SANDBOX_DATABASE_URL` (one-line tasks item). It also names `OTS_CALENDARS`, which no code reads; left alone.

### Deploy files (S9, no secret values)

- **`Dockerfile`:** `rust:1-bookworm` builds `cargo build --release --locked -p kyrbeis-api` from `Cargo.toml`, `Cargo.lock`, `skeleton/crates`. `debian:bookworm-slim` runs it with `ca-certificates`, a system user (`USER` set), `ENV KYRBEIS_API_ADDR=0.0.0.0:8080`, `EXPOSE 8080`.
- **`.dockerignore`:** `target`, `node_modules`, `.git`, `.env*`.
- **`render.yaml`:** one `type: web`, `runtime: docker`, `plan: free` (UptimeRobot pings `/health` against the free plan's idle sleep), `healthCheckPath: /health`, `PORT: "8080"`, and `sync: false` for the six variables of S9.3.
- **`ci.yml`:** on `push` and `pull_request`; Postgres 17 service with `POSTGRES_HOST_AUTH_METHOD: trust`, `DATABASE_URL` without a password; checkout, Rust stable (`rustfmt, clippy`), nextest, Node and pnpm, `pnpm install --frozen-lockfile`. Role step: `PW=$(openssl rand -hex 16)`, `::add-mask::`, `psql -v pw="$PW"` runs `CREATE ROLE sandbox_tamper LOGIN PASSWORD :'pw'`, and the URL goes to `$GITHUB_ENV`; the migration finds the role and only fences it. Then the commands of S9.4.

## Data Models

| Item | Shape |
|---|---|
| 200 response | `{ "sandbox_ledger_id": "sandbox-<uuid>", "notice": NOTICE }` |
| `NOTICE` | "This ledger is a throwaway. It is never anchored to Bitcoin and will be deleted within 24 hours. A database role with write rights can change rows; Kyrbeis detects such changes, it does not prevent them." |
| `sandbox.sandboxes` | `ledger_id text PK`, `created_at_secs bigint NOT NULL` (from the injected clock) |

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system. Properties bridge human-readable specifications and machine-verifiable guarantees.*

### Property 1: Rate limiter matches a rolling-window model and stays bounded

For any sequence of requests `(ip, t)` with non-decreasing `t`, `admit` returns true exactly when fewer than 5 admitted requests from the same /64 or IPv4 address have `t' > t - 3600`; refused requests are not recorded; after every step each key holds at most 5 timestamps and the key count is at most `max_keys`.

**Validates: Requirements S6.1, S6.2, S6.4**

### Property 2: Client IP resolution

For any header text and any optional socket address, `client_ip` returns the header's address when the text parses as an IP, otherwise the socket address, otherwise `0.0.0.0`, and never panics.

**Validates: Requirements S6.3**

### Property 3: Purge removes exactly the oldest expired ledgers

For any set of creation times and any `now`, one purge over the in-memory registry removes the expired ledgers (`created < now - 86_400`), oldest first, at most 100, and keeps every other ledger, including all younger than 24 hours.

**Validates: Requirements S7.1, S7.2, S7.3**

S1 to S5, S8 and S9 need no property test: they are database, file or one-input behaviour, proven by example tests.

## Error Handling

| Case | Status | Code | Source |
|---|---|---|---|
| Sandbox_Url unset | 503 | `sandbox_disabled` | `SandboxError::Disabled`, S8.3 |
| Sixth request from one IP within an hour | 429 | `sandbox_rate_limited` | gate, S6.2 |
| Tamper_Update changed 0 or 2+ rows; any store or connection failure | 500 | `internal` | `TamperMismatch`, `Store`, S2.5 |
| Sandbox id absent on a read route | 404 | `unknown_ledger` | existing mapping, S3.2 |
| Digest of a sandbox id on `GET anchors` | 404 | `unknown_anchor` | `get_anchor` returns `None` |

`ApiError` gains `sandbox_disabled()` and `sandbox_rate_limited()` with fixed messages, and `From<SandboxError>` is exhaustive. The gate refuses before `create_sandbox`, so a 429 creates nothing. A purge failure logs the error code only.

## Testing Strategy

Property tests use `proptest` with `cases: 256`, `failure_persistence` under `tests/regressions/` and a `// proves S..` comment. Properties 1 and 3 live in `kyrbeis-sandbox/tests`, Property 2 in `kyrbeis-api/tests`. The example tests in `kyrbeis-api/tests/sandbox.rs` are Postgres_Tests: they skip with a printed notice unless `DATABASE_URL` and `KYRBEIS_SANDBOX_DATABASE_URL` are both set (CI sets both). `tests/support/sandbox_rig.rs` builds a `Config` with `from_lookup` (temporary `KYRBEIS_MIRROR_DIR`), calls `compose::build` and mounts `router_with_clock` with a `FakeLoopClock`; another helper opens a pool from the Sandbox_Url, the `sandbox_tamper` login.

| Test | Built how |
|---|---|
| `sandbox_tamper_is_detected` | `POST /sandbox` without a token; body has exactly two keys; `GET verify` shows `revision_altered` with seq 1, `payments`, `a2`, version 0 |
| `sandbox_cannot_touch_real_ledgers` | tamper pool runs `SELECT`, `UPDATE`, `DELETE` on each real table and expects SQLSTATE `42501`; in `sandbox`, `DELETE` and `UPDATE` of `leaf_hash` are refused, `UPDATE` of `canonical_bytes` works |
| `sandbox_is_never_anchored` | after create and `digest_pass`: no `anchors` or `outbox` row for the id, the catalog lacks it, `sandbox` has no such tables; an `AnchorWorker::tick` over the test pool with `MemoryCalendar` and `MemoryHeaders` (no network) adds no anchor row |
| `sandbox_rate_limit_allows_five_then_429` | five 200s with `True-Client-IP`, a 429 with `sandbox_rate_limited` and unchanged sandbox ledger count, another IP gets 200, `FakeLoopClock` +3601 s admits again |
| `sandbox_expired_ledgers_are_removed` | `FakeSandboxClock` starts at epoch 1_000_000, far below real rows, so parallel tests lose nothing; 101 `record`ed ids plus one real `create_sandbox`: a pass at +86_399 s removes none, at +86_401 s exactly 100, the next the rest |
| `sandbox_disabled_without_config` | `MemoryWiring` router: 503 `sandbox_disabled`, `ledger_ids` empty (no Postgres needed) |
| `tamper_matching_no_row_deletes_the_sandbox` (S2.5) | `create_sandbox` with a `Tamperer` that runs `PgTamperer` on a different id gets 0 rows; the ledger is then absent |
| `kyrbeis-pg/tests/sandbox_migration.rs` (S4.1, S4.4) | migrate three times; no triggers on sandbox tables; real triggers unchanged |

The existing `layering.rs` and the `.env.example` test (`VARS` grows by one) cover S8.2, S8.4 and NFR-1. S9 is checked by the "Final checks" task.

## Departures from brief and open risks

- **Column-level `UPDATE`** on `canonical_bytes`, narrower than S4.2's table-level `UPDATE`.
- **Render does not document a client IP header.** `True-Client-IP` rests on a feedback thread and one captured request. If it disappears, the fallback is the socket address, which on Render is a proxy, so all visitors share one bucket (5 per hour in total). The after-deploy phone check must create a sandbox from two networks.
- **`sandbox_enabled()`** is an addition to `Backend` so the handler can answer 503 before counting (S6.5).
- **Trust auth in CI.** The service container has no password, so the random Tamper_Role password is set but not checked; grants still prove confinement.
- **Neon pooler.** `SET search_path` is session state, so `DATABASE_URL` should use Neon's direct (unpooled) endpoint. Creating the role in SQL needs `CREATEROLE`.
- **Revoking `PUBLIC` on schema `public`** can break a login role other than the migrating one.
- **No mirror for sandboxes.** Verification can show altered rows and digest mismatches but not deleted rows or a shortened tail.
- **No global cap**; the purge bounds storage. `render.yaml` also sets `PORT`.
- `requirements.md` is unchanged.
