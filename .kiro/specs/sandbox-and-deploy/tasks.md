# Implementation Plan: sandbox-and-deploy

## Overview

Rust, test first inside every task. Requirement ids (S1..S9, NFR-1) come from requirements.md; design pieces (D1..D3, Property 1..3, file names) come from design.md. The Implementer agent writes code and tests.

Test-run rules for every task:
- Write the task's tests first, implement, then run only that task's tests once with the narrowest target: `cargo nextest run -p <crate> --test <file>`.
- A run that returns -1 with no output is a timeout: start it once in the background, read the result and move on.
- No extra re-runs, no "show it failing" steps, no checkpoints that wait for the user.
- If a permission rule blocks a write, stop and tell the user the path and exact content.
- Tests may skip only when `DATABASE_URL` or `KYRBEIS_SANDBOX_DATABASE_URL` is unset, as the design says.
- Property tests: 256 cases, `failure_persistence` under `tests/regressions/`, a `// proves S..` comment.

## Tasks

- [x] 1. Configuration
  - [x] 1.1 Add `KYRBEIS_SANDBOX_DATABASE_URL=` to `.env.example` and to `VARS` in `kyrbeis-api/tests/config.rs`; add a sentinel to the redaction test
    - Tests first: `env_example_lists_every_variable_with_an_empty_value` and the redaction test
    - _Requirements: S8.1, S8.2_
  - [x] 1.2 Add `Config.sandbox_database_url: Option<String>` (empty is unset, `[redacted]` in Debug); rename `SANDBOX_DATABASE_URL` to `KYRBEIS_SANDBOX_DATABASE_URL` in `.kiro/steering/deploy.md`
    - _Requirements: S8.1, S8.4_

- [x] 2. Crate `kyrbeis-sandbox`
  - [x] 2.1 Add the crate (depends on `kyrbeis-ledger` and `kyrbeis-verification` only); write tests for `demo::blocks` (3 puts in block 0, 1 in block 1, seq 1 holds `ORIGINAL_AMOUNT`) and the constants, then `domain/demo.rs`, `notice.rs`, `error.rs`
    - _Requirements: S1.1, S1.3, S1.5, S2.2, NFR-1.1_
  - [x] 2.2 Write the Property 1 test against a rolling-window model, then `domain/rate_limit.rs`
    - **Property 1: Rate limiter matches a rolling-window model and stays bounded**
    - Includes /64 masking, `MAX_KEYS` sweep, refused requests not recorded
    - **Validates: S6.1, S6.2, S6.4**
  - [x] 2.3 Write the Property 3 test over `MemorySandboxRegistry` and example tests for `create_sandbox` (record first, tamper mismatch deletes the ledger, id has the `sandbox-` prefix) and `verify_sandbox`; then `app/ports.rs`, `create.rs`, `purge.rs`, `verify.rs`, `absent.rs`, `memory.rs`
    - **Property 3: Purge removes exactly the oldest expired ledgers**
    - **Validates: S2.5, S3.1, S3.3, S5.1, S7.1, S7.2, S7.3**

- [x] 3. Migration 0003
  - [x] 3.1 Write `kyrbeis-pg/tests/sandbox_migration.rs` (migrate three times, no triggers on sandbox tables, real triggers unchanged, no `outbox` or `anchors` in `sandbox`), then `migrations/0003_sandbox.sql` with schema, tables, `sandbox.sandboxes`, role and grants
    - _Requirements: S4.1, S4.2, S4.4, S5.3_
  - [x] 3.2 Write `docs/sandbox-setup.md` with the one-time login password steps for local, Neon and CI (no password values)
    - _Requirements: S4.1, S9.5, NFR-1.4_

- [x] 4. Postgres adapters (`kyrbeis-pg/src/sandbox`)
  - [x] 4.1 Write a unit test that `TAMPER_SQL` contains `ORIGINAL_AMOUNT` and `TAMPERED_AMOUNT`; then `tamper.rs` (`PgTamperer`, `TAMPER_SQL`, returns rows affected)
    - _Requirements: S2.1, S2.2, S2.3, S2.4_
  - [x] 4.2 Add `mod.rs` (`connect_sandbox_schema` with `SET search_path TO sandbox`, `connect_url`), `journal.rs` (`SandboxJournal`, `SandboxDigests` pass `&[]` events) and `registry.rs` (`PgSandboxRegistry`)
    - Covered by the API tests in task 5; `kyrbeis-pg` depends on `kyrbeis-sandbox` for the traits
    - _Requirements: S1.5, S5.1, S7.2, NFR-1.1_

- [x] 5. API wiring
  - [x] 5.1 Write the Property 2 test, then `sandbox.rs` pieces `client_ip` and `SandboxGate`
    - **Property 2: Client IP resolution**
    - **Validates: S6.3**
  - [x] 5.2 Write `sandbox_disabled_without_config` (MemoryWiring router, 503 `sandbox_disabled`, no ledgers) and the `tests/errors.rs` cases for `sandbox_disabled` and `sandbox_rate_limited`; then the defaulted `Backend` methods (D2), `ApiError` constructors and `From<SandboxError>`, the `POST /sandbox` handler, the public route in `routes/table.rs`, the new `tests/openapi.rs` `EXPECTED` entry, `AppState` gate and `router_with_clock`
    - _Requirements: S1.2, S1.4, S6.2, S6.5, S8.3, NFR-1.2, NFR-1.6_
  - [x] 5.3 Write `tests/support/sandbox_rig.rs` and the Postgres tests `sandbox_tamper_is_detected`, `tamper_matching_no_row_deletes_the_sandbox`, `sandbox_cannot_touch_real_ledgers`, `sandbox_is_never_anchored`; then `sandbox_part.rs`, `sandbox_macro.rs`, `sandbox_routed.rs` (D1), `PgSandbox` in `compose.rs`, `FakeSandboxClock`/`SystemClock` impls, `get_anchor` answering `None` for sandbox ids
    - _Requirements: S1.1, S1.5, S2.1, S2.5, S3.1, S3.2, S3.3, S4.3, S5.1, S5.2, S5.4, S8.4_
  - [x] 5.4 Write `sandbox_rate_limit_allows_five_then_429` and `sandbox_expired_ledgers_are_removed`; then `loops/purge.rs`, the third task in `loops/runner.rs`, and `main.rs` with `into_make_service_with_connect_info`
    - _Requirements: S6.1, S6.2, S6.3, S6.4, S7.1, S7.2, S7.3, S7.4_

- [x] 6. Deploy files
  - [x] 6.1 Add `Dockerfile` and `.dockerignore` (multi-stage release build, non-root user, `0.0.0.0:8080`)
    - _Requirements: S9.1, S9.6_
  - [x] 6.2 Add `render.yaml` (one Docker web service, `/health`, `sync: false` variables)
    - _Requirements: S9.2, S9.3, S9.6_
  - [x] 6.3 Add `.github/workflows/ci.yml` (Postgres 17 service, run-time random Tamper_Role password through the job environment, fmt, clippy, nextest, pnpm test and typecheck)
    - _Requirements: S9.4, S9.5, S9.6_

- [ ] 7. Final checks
  - Not done: only 7.1 below is open; it waits for the stop report and the user's go-ahead, and no final-check results are recorded.
  - [~] 7.1 STOP before this task. Report to the user: tasks done, tests per task with pass counts, anything that timed out without a result, and departures from the design. Then, with the user's go-ahead, run: workspace `cargo nextest run --workspace`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`, `pnpm -r test`, `pnpm -r typecheck`; line counts (every file at most 280 lines); `git diff` on `skeleton/vectors`, `skeleton/packages/hash`, `skeleton/packages/console-kit` and `.kiro/agents` shows nothing; a grep that no secret value appears; S9 file review; then the Reviewer agent
    - Not done: the stop report was not acknowledged by the user and the final checks were not recorded.
    - _Requirements: S9.1, S9.2, S9.3, S9.4, S9.5, S9.6, NFR-1.3, NFR-1.4, NFR-1.5_

## Notes

- All tests are required, none optional.
- Task 7 is last and nothing depends on it.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1", "6.1"] },
    { "id": 1, "tasks": ["1.2", "2.1", "6.2"] },
    { "id": 2, "tasks": ["2.2", "2.3", "3.1"] },
    { "id": 3, "tasks": ["3.2", "4.1"] },
    { "id": 4, "tasks": ["4.2", "5.1"] },
    { "id": 5, "tasks": ["5.2"] },
    { "id": 6, "tasks": ["5.3"] },
    { "id": 7, "tasks": ["5.4", "6.3"] },
    { "id": 8, "tasks": ["7.1"] }
  ]
}
```
