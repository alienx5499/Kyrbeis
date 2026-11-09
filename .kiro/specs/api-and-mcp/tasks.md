# Implementation Plan: api-and-mcp

## Overview

Rust, test first inside every task. Design decisions D1 to D4 and the file layout come from design.md.

Run rule for every task: write the task's tests first, implement, then run only that task's test targets once and move on. A run that returns -1 with no output is a timeout: continue and report which tests have no result. Every test written is run once before its task ends.

## Tasks

- [x] 1. Scaffolding and Send spike
  - [x] 1.1 Add the `kyrbeis-api` and `kyrbeis-mcp` crates with per-crate dependencies and empty modules
    - _Requirements: API-1.1, API-1.4_
  - [x] 1.2 Write the Send spike test, then the `Backend` object-safe trait shell and `impl_backend!` macro for one concrete memory wiring
    - Confirms Open Point 1; if the futures are not Send, record the finding in the task notes and stop
    - _Requirements: API-1.5_

- [x] 2. Configuration files and redaction
  - [x] 2.1 Write `tests/config.rs` (defaults, refusal cases, redaction, `.env.example`, `mcp.json`), then `config.rs`, `.env.example` and `.kiro/settings/mcp.json`
    - _Requirements: CFG-1.1, CFG-1.2, CFG-1.3, CFG-1.4, CFG-1.5, CFG-1.6_

- [x] 3. Errors, Backend and memory wiring
  - [x] 3.1 Write `tests/errors.rs`, then `http/error.rs` with exhaustive mappings and fixed messages
    - _Requirements: API-3.1, API-3.2, API-3.3, API-3.4, API-3.5, API-3.6_
  - [x] 3.2 Write the property test for error body safety, then make it pass
    - **Property 1: Error bodies are safe**
    - **Validates: API-3.1, API-3.5, API-3.6**
  - [x] 3.3 Complete `Backend`, request and response structs, `json/` mappings, `SystemClock`, `UuidIds`, `Catalog` and `MemoryWiring`
    - _Requirements: API-1.5, API-2.3, API-2.4_

- [x] 4. Routes and OpenAPI
  - [x] 4.1 Write `tests/routes_flow.rs` and `tests/openapi.rs`, then the route table, handlers, `AppState`, `router()` and `openapi.rs`
    - _Requirements: API-1.5, API-1.6, API-2.1, API-2.2, API-2.3, API-2.4, API-2.5, API-2.6, API-6.1, API-6.2_
  - [x] 4.2 Write the property test for history, then make it pass
    - **Property 6: History keeps superseded revisions**
    - **Validates: API-2.5**
  - [x] 4.3 Write the property test for served inclusion proofs, then make it pass
    - **Property 7: Served inclusion proofs verify**
    - **Validates: API-2.6**

- [x] 5. Authorization, limits, floats and CORS
  - [x] 5.1 Write `tests/auth.rs` and `tests/limits.rs`, then `http/auth.rs`, `http/body.rs` and `http/cors.rs`
    - _Requirements: API-4.1, API-4.2, API-4.3, API-4.4, API-4.5, API-5.1, API-5.2, API-5.3, API-5.4_
  - [x] 5.2 Write the property test for write authorization, then make it pass
    - **Property 3: Write authorization**
    - **Validates: API-4.1, API-4.2, API-4.4**
  - [x] 5.3 Write the property test for float rejection, then make it pass
    - **Property 2: Floats never reach the journal**
    - **Validates: API-5.3**

- [x] 6. Loops
  - [x] 6.1 Write `tests/loops.rs` with the fake clock, then `loops/` (`due`, digest pass, anchor pass, mirror sync, runner with spawn isolation)
    - _Requirements: LOOP-1.1, LOOP-1.2, LOOP-1.3, LOOP-2.1, LOOP-2.2, LOOP-2.3, LOOP-2.4, LOOP-3.1, LOOP-3.2_
  - [x] 6.2 Write the property test for scheduling, then make it pass
    - **Property 4: Loop scheduling**
    - **Validates: LOOP-1.1, LOOP-2.1**
  - [x] 6.3 Write the property test for idempotent digest passes, then make it pass
    - **Property 5: Digest pass is idempotent without writes**
    - **Validates: LOOP-1.1, LOOP-1.2**
  - [x] 6.4 Write the property test for mirror sync, then make it pass
    - **Property 8: Mirror sync is idempotent and monotonic**
    - **Validates: LOOP-2.2, LOOP-2.3, LOOP-2.4**

- [x] 7. Composition root and main
  - [x] 7.1 Write the layering and line-count tests, then `compose.rs` (`PgWiring`, `AnyMirror`, `catalog_pg.rs`), `main.rs` and loop spawning
    - _Requirements: API-1.2, API-1.4, CFG-1.1, CFG-1.2, CFG-1.3, CFG-1.5, LOOP-3.2_

- [x] 8. Postgres flow and tamper test
  - [x] 8.1 Write `tests/pg_flow.rs` and `tests/support/tamper.rs` (skipped without `DATABASE_URL`), then fix any wiring gaps
    - _Requirements: PG-1.1, PG-1.2, PG-1.3, PG-1.4, NFR-1.1, NFR-1.2_

- [x] 9. MCP server
  - [x] 9.1 Write `kyrbeis-mcp/tests/tools.rs` against a loopback Router, then `config.rs`, `client.rs`, `tools.rs` and `main.rs`
    - _Requirements: API-1.3, MCP-1.1, MCP-1.2, MCP-1.3, MCP-1.4, MCP-1.5, MCP-1.6, MCP-1.7_

- [x] 10. Property test settings
  - [x] 10.1 Write a test that every property test uses at least 256 cases, names its requirement id and persists failures to `tests/regressions/`, then fix any that do not
    - _Requirements: NFR-1.3, NFR-1.4_

- [x] 11. Final checks
  - [x] 11.1 Run, in order: docker compose up for Postgres; `cargo test --workspace` with `DATABASE_URL` set; a second run of the workspace tests on the same database; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --check`; line counts (every file at most 280 lines); `git diff` on the protected paths (existing crates, `skeleton/vectors/vectors.json`, `skeleton/packages`, `.kiro/agents`); a grep that no secret value appears in the repo; then the Reviewer agent
    - _Requirements: API-1.1, API-1.4, CFG-1.5, NFR-1.1, NFR-1.2_

## Notes

- All tests are required, none optional.
- Task 11 is last and nothing depends on it.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["2.1", "3.1"] },
    { "id": 3, "tasks": ["3.2", "3.3"] },
    { "id": 4, "tasks": ["4.1"] },
    { "id": 5, "tasks": ["4.2", "4.3", "5.1"] },
    { "id": 6, "tasks": ["5.2", "5.3", "6.1"] },
    { "id": 7, "tasks": ["6.2", "6.3", "6.4", "7.1"] },
    { "id": 8, "tasks": ["8.1", "9.1"] },
    { "id": 9, "tasks": ["10.1"] },
    { "id": 10, "tasks": ["11.1"] }
  ]
}
```
