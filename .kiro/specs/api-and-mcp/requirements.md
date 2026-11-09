# Requirements Document

## Introduction

This feature makes Kyrbeis usable from outside: an HTTP API for apps and the console, an MCP server for agents, and background loops that issue digests, anchor them and publish them to the public mirror. `kyrbeis-api` is the composition root. Kyrbeis detects tampering without preventing it; history is protected only once an anchor is confirmed. 

## Glossary

- **Api_Crate**: `skeleton/crates/kyrbeis-api`, an Axum binary plus lib. **Router**: the lib function building the Axum router from ports, usable in-process. **Compose**: `src/compose.rs`, the only module constructing adapters.
- **Mcp_Crate**: `skeleton/crates/kyrbeis-mcp`, an `rmcp` stdio binary. **Api_Client**: its HTTP client.
- **Existing_Handlers**: the `kyrbeis-ledger` handlers, `verify_ledger` and `AnchorWorker::tick`.
- **Write_Route**: any `POST` route. **Read_Route**: any `GET` route. **Write_Token**: env `KYRBEIS_API_TOKEN`. **Error_Body**: `{ "error": code, "message": short text }`.
- **Digest_Loop**, **Anchor_Loop**: the background loops. **Fake_Clock**: a hand-advanced test clock.
- **Memory_Adapters**: the in-memory stores, outbox, calendar, headers and mirror of existing crates. **Postgres_Test**: a test skipped when `DATABASE_URL` is unset.
- **Tamper_Helper**: the `tamper` and `purge` pattern in `kyrbeis-verification/tests/support/tamper.rs`.
- **Fixtures**: `confirmed.ots` (`kyrbeis-ots`) and `block-358391.hex` (`kyrbeis-btc-headers`).

## Requirements

### API-1: Crates and layering

**User Story:** As a maintainer, I want layering kept, so that adapters are swappable.

#### Acceptance Criteria

1. THE Api_Crate and THE Mcp_Crate SHALL join the workspace through the `skeleton/crates/*` glob, and the feature SHALL change no existing crate, `skeleton/vectors/vectors.json`, `skeleton/packages` or `.kiro/agents`.
2. THE Api_Crate SHALL construct adapters only in Compose.
3. THE Mcp_Crate SHALL construct no adapter and reach the ledger only through the Api_Client.
4. THE Api_Crate SHALL keep routes, loops, configuration and error mapping in separate modules of at most 280 lines.
5. THE Router SHALL map each route onto one Existing_Handler and contain no business rule.
6. THE Api_Crate SHALL keep every `POST` returning only an id or an error, and every `GET` read-only.

### API-2: Routes

**User Story:** As an app developer, I want a small HTTP surface, so that I can record and prove facts.

#### Acceptance Criteria

1. THE Router SHALL serve `POST /ledgers`, `POST /ledgers/{l}/tables`, `POST /ledgers/{l}/blocks` and `POST /ledgers/{l}/digests`.
2. THE Router SHALL serve `GET /ledgers/{l}/documents/{t}/{id}`, `GET /ledgers/{l}/documents/{t}/{id}/history`, `GET /ledgers/{l}/digests`, `GET /ledgers/{l}/proofs/inclusion?seq=&digest=`, `GET /ledgers/{l}/proofs/consistency?from=&to=`, `GET /ledgers/{l}/anchors/{digest_id}`, `GET /ledgers/{l}/verify`, `GET /health` and `GET /openapi.json`.
3. WHEN a block request carries writes, THE Router SHALL pass each write's table, document id, expected version, operation, actor and reason to `commit_block`.
4. WHEN a block commits, THE Router SHALL return the block height; WHEN a ledger is created, the ledger id; WHEN a digest is issued, the digest id.
5. WHEN the history of a document with two writes is requested, THE Router SHALL return both revisions, the older as a superseded revision. Test: `post_block_then_get_history`, `history_shows_superseded_versions`.
6. WHEN an inclusion proof is returned, THE proof SHALL verify with `kyrbeis-hash` against the digest root. Test: `inclusion_proof_verifies_with_kyrbeis_hash`.

### API-3: Errors

**User Story:** As a client developer, I want predictable error bodies, so that failures leak no internals.

#### Acceptance Criteria

1. IF a request fails, THEN THE Router SHALL return an Error_Body with a stable `error` code and a message of at most 200 characters.
2. IF a write has an `expected_version` that does not match the current revision, THEN THE Router SHALL return status 409.
3. IF the ledger, table, document or digest is unknown, THEN THE Router SHALL return status 404.
4. IF the input is malformed, THEN THE Router SHALL return status 400.
5. IF a store or adapter fails, THEN THE Router SHALL return status 500, code `internal`, and a fixed message.
6. THE Error_Body SHALL contain no SQL, URL, stack trace, file path or secret. Test: `error_body_has_no_sql`; it provokes a store failure and searches the body for SQL keywords.

### API-4: Write authorization

**User Story:** As an operator, I want writes protected and reads public, so that anyone can check.

#### Acceptance Criteria

1. WHEN a Write_Route request lacks a valid bearer `Authorization` header, THE Router SHALL return 401 with an Error_Body and write nothing. Test: `write_without_token_is_401`.
2. THE Router SHALL compare the supplied token with the Write_Token in constant time.
3. THE Api_Crate SHALL read the Write_Token only from env `KYRBEIS_API_TOKEN`.
4. IF `KYRBEIS_API_TOKEN` is unset or empty, THEN THE Router SHALL refuse every Write_Route with 503 and write nothing, even with a token. Test: `write_when_token_unset_is_refused`.
5. THE Router SHALL serve every Read_Route, including verify, without a token.

### API-5: Request limits and CORS

**User Story:** As an operator, I want input bounded, so that requests cannot exhaust memory.

#### Acceptance Criteria

1. THE Router SHALL accept bodies of at most 1 MiB and return 413 above that. Test: `body_cap`.
2. THE Router SHALL return 415 for a non-`application/json` body.
3. IF a request body has a JSON number that is not an integer below 2^53, THEN THE Router SHALL return 400 with the code `float_rejected` and write nothing. Test: `floats_rejected`.
4. THE Router SHALL allow cross-origin requests only from origins in env `KYRBEIS_CONSOLE_ORIGINS`, and none when unset.

### API-6: OpenAPI document

**User Story:** As a frontend developer, I want a machine-readable contract, so that clients match the routes.

#### Acceptance Criteria

1. THE Router SHALL serve at `GET /openapi.json` an OpenAPI document listing every API-2 route with its method.
2. THE Api_Crate SHALL fail a test that finds a registered route absent from the document. Test: `every_route_in_openapi`.

### LOOP-1: Digest loop

**User Story:** As an operator, I want digests issued on a schedule and on demand, so that every revision is covered soon.

#### Acceptance Criteria

1. WHEN one hour has passed on the Fake_Clock or clock since the last run, THE Digest_Loop SHALL issue one digest for each ledger with revisions after the tip of its newest digest. Test: `hourly_digest_loop_issues_one_digest_per_ledger_with_new_revisions`.
2. WHILE a ledger has no revisions after its newest digest, THE Digest_Loop SHALL issue no digest for it. Test: `idle_ledger_gets_no_digest`.
3. WHEN `POST /ledgers/{l}/digests` is called, THE Router SHALL issue a digest for that ledger through `issue_digest` at once.

### LOOP-2: Anchor and mirror loop

**User Story:** As an operator, I want digests anchored and published, so that deletion is detectable.

#### Acceptance Criteria

1. WHEN one minute has passed on the clock since the last run, THE Anchor_Loop SHALL call `AnchorWorker::tick`.
2. WHEN a digest exists that the Mirror has no entry for, THE Anchor_Loop SHALL publish a Mirror entry for it without a proof.
3. WHEN the anchor of a digest becomes `Confirmed`, THE Anchor_Loop SHALL publish the same entry again with the `.ots` proof bytes. Test: `anchor_loop_publishes_digest_then_adds_proof_on_confirm`, with a fake calendar, the Fixtures and Memory_Adapters.
4. THE Anchor_Loop SHALL rely on the idempotent publishing of the Mirror, so that a restart is harmless.

### LOOP-3: Loop failure isolation

**User Story:** As an operator, I want loop failures isolated, so that verification stays available.

#### Acceptance Criteria

1. IF a loop run returns an error, THEN THE Api_Crate SHALL log the error code and run the loop at the next interval.
2. IF a loop run panics or errors, THEN THE Api_Crate SHALL keep serving HTTP. Test: `loop_error_does_not_stop_server`.

### CFG-1: Configuration

**User Story:** As an operator, I want configuration from the environment only, so that no secret is committed or logged.

#### Acceptance Criteria

1. THE Api_Crate SHALL read `DATABASE_URL`, `KYRBEIS_API_TOKEN`, `KYRBEIS_CONSOLE_ORIGINS`, `KYRBEIS_MIRROR_DIR` or `KYRBEIS_MIRROR_REPO` with `KYRBEIS_MIRROR_TOKEN`, and two header source URLs, only from env.
2. THE Api_Crate SHALL default the two header source URLs to mempool.space and blockstream.info.
3. IF no mirror is configured, or `KYRBEIS_MIRROR_REPO` is set without `KYRBEIS_MIRROR_TOKEN`, THEN THE Api_Crate SHALL refuse to start.
4. THE repository SHALL contain `.env.example` listing every variable of the Api_Crate and Mcp_Crate with an empty value.
5. THE Api_Crate and THE Mcp_Crate SHALL never log or write the Write_Token, database URL or mirror token, including in Debug output.
6. THE repository SHALL contain `.kiro/settings/mcp.json` registering the Mcp_Crate for Kiro, with secrets only as `${VAR}`.

### MCP-1: MCP tools

**User Story:** As an agent, I want a few tools to record and check facts, so that my actions become provable.

#### Acceptance Criteria

1. THE Mcp_Crate SHALL expose the tools `record_fact` (ledger, table, document_id, data, actor, reason), `history`, `verify`, `get_digest` and `prove` (inclusion), each as a call to the matching API route.
2. THE Mcp_Crate SHALL require `KYRBEIS_API_URL`, and `KYRBEIS_API_TOKEN` for `record_fact` only.
3. IF the API returns an Error_Body, THEN THE Mcp_Crate SHALL return a tool error with the `error` code and message only.
4. WHEN `record_fact` succeeds and `verify` follows, THE tools SHALL report the written revision in a clean ledger. Test: `mcp_record_fact_then_verify`.
5. WHEN `verify` is called on a ledger with no findings, THE Mcp_Crate SHALL report it clean. Test: `mcp_verify_reports_clean`.
6. IF `record_fact` is called without `KYRBEIS_API_TOKEN`, THEN THE Mcp_Crate SHALL return a tool error and write nothing. Test: `mcp_record_fact_without_token_fails`.
7. THE MCP tests SHALL run the Router on a loopback port with the tools against it.

### PG-1: Postgres flow and tamper check

**User Story:** As an auditor, I want the flow proven on Postgres, so that a superuser edit is detected.

#### Acceptance Criteria

1. THE Postgres_Test SHALL run the `post_block_then_get_history` flow against `kyrbeis-pg` stores.
2. WHEN facts are recorded through the API and the Tamper_Helper then changes the bytes of one revision, THE `GET /ledgers/{l}/verify` SHALL report `RevisionAltered` naming that revision. Test: `verify_names_altered_revision_over_postgres`.
3. THE tamper step SHALL use the Tamper_Helper pattern: one transaction with `SET LOCAL lock_timeout`, `pg_advisory_xact_lock` on the shared tamper key and `SET LOCAL session_replication_role = replica`, and no `ALTER TABLE`.
4. THE tamper test SHALL use its own ledger and UUID document ids, and purge its rows through the Tamper_Helper afterwards.

### NFR-1: Test conditions

**User Story:** As a maintainer, I want tests that do not interfere, so that the suite is reliable.

#### Acceptance Criteria

1. THE tests SHALL run under `cargo nextest`, one process per test, in parallel, against one shared Postgres.
2. THE tests SHALL lock no table, leave no undecodable rows and use no rows made by another test; document ids SHALL be UUIDs.
3. THE HTTP tests SHALL call the Router in-process with Memory_Adapters, except the MCP tests of MCP-1.7.
4. THE Api_Crate SHALL keep every proptest failure seed file, and every property test SHALL run at least 256 cases and name its requirement id.
