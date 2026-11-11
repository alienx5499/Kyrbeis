# Requirements Document

## Introduction

A visitor presses "Be the DBA" on the live site. The API copies a demo Ledger into a throwaway sandbox, a separate low-privilege database role silently alters one Revision, and the visitor then watches Verification catch it. The sandbox shows detection, not prevention: a database role with write rights can change rows, and Kyrbeis finds the change. Real Ledgers are never touched, and a sandbox Ledger is never anchored to Bitcoin. The feature also adds the files that deploy the API on Render, the database on Neon and the console on Vercel (`.kiro/steering/deploy.md`), and a CI workflow.

Out of scope: the "Be the DBA" button and console page (they call `POST /sandbox`), the Vercel project settings, and any change to `skeleton/vectors`, `skeleton/packages/hash`, `skeleton/packages/console-kit` or `.kiro/agents`.

## Glossary

- **Sandbox_Ledger**: a Ledger that lives only in the Sandbox_Schema; its id starts with `sandbox-`.
- **Sandbox_Schema**: the Postgres schema `sandbox`, with its own copies of the Ledger tables, created by a migration in `kyrbeis-pg`.
- **Demo_Ledger**: the fixed demo definition (one Table, a fixed set of Documents, committed as Blocks, plus one Digest) written into a new Sandbox_Ledger. It is code, not a copy of any real Ledger.
- **Tamper_Role**: the Postgres role `sandbox_tamper`, with rights only on the Sandbox_Schema.
- **Tamper_Update**: the one constant `UPDATE` that the Tamper_Role runs, described in S2.
- **Sandbox_Service**: the application commands `create_sandbox` and `purge_expired_sandboxes`, behind ports.
- **Sandbox_Route**: `POST /sandbox`, in `skeleton/crates/kyrbeis-api/src/sandbox.rs`, registered in `routes/table.rs`.
- **Sandbox_Url**: env `KYRBEIS_SANDBOX_DATABASE_URL`, the Tamper_Role connection string.
- **Anchor_Worker**: `AnchorWorker::tick` in `kyrbeis-anchoring`, fed by the `DigestCreated` outbox rows of the real schema.
- **Real_Tables**: the tables of migrations 0001 and 0002 in the default schema.
- **Postgres_Test**: a test skipped when `DATABASE_URL` is unset. **Fake_Clock**: a hand-advanced test clock.
- **Deploy_Files**: `render.yaml`, `Dockerfile`, `.dockerignore` and `.github/workflows/ci.yml`.

## Requirements

### S1: Create a sandbox

**User Story:** As a visitor, I want my own throwaway Ledger, so that I can try tampering without harming anything.

#### Acceptance Criteria

1. WHEN a client sends `POST /sandbox` and the Sandbox_Url is set, THE Sandbox_Service SHALL write the Demo_Ledger into the Sandbox_Schema under a new unique `sandbox-` id, with valid leaf hashes and one stored Digest.
2. WHEN the Tamper_Update has run, THE Sandbox_Route SHALL answer 200 with JSON `{ "sandbox_ledger_id", "notice" }`.
3. THE `notice` SHALL say in plain words that the Ledger is a throwaway, is never anchored to Bitcoin, and will be deleted within 24 hours.
4. THE Sandbox_Route SHALL accept requests without the write token, SHALL read no request body, and SHALL return only the id and the fixed notice.
5. THE Sandbox_Service SHALL read and write only the Sandbox_Schema; the Demo_Ledger SHALL NOT be built from any Real_Tables row.

### S2: Tamper with one Revision

**User Story:** As a visitor, I want a row changed behind the ledger's back, so that I see what a rogue database administrator could do.

#### Acceptance Criteria

1. AFTER the Demo_Ledger is written, THE Sandbox_Service SHALL run the Tamper_Update once, on a connection made with the Sandbox_Url.
2. THE Tamper_Update SHALL be one constant SQL string that changes one field inside `canonical_bytes` of the Revision at `seq` 1, leaves `leaf_hash` unchanged, and binds only the Sandbox_Ledger id.
3. THE Tamper_Update SHALL bypass the Ledger write path: no block commit, no new Revision, no Digest.
4. THE design SHALL document the column, the field and the new value, and no request input SHALL reach the SQL text.
5. IF the Tamper_Update changes a number of rows other than one, THEN THE Sandbox_Service SHALL delete the new Sandbox_Ledger and return 500 with code `internal`.

### S3: Verification catches it

**User Story:** As a visitor, I want the verifier to name the change, so that I see detection work.

#### Acceptance Criteria

1. WHEN a client sends `GET /ledgers/{sandbox_ledger_id}/verify` after S2, THE API SHALL report a Tamper finding of kind `revision_altered` that names `seq` 1, the Table, the Document and the version of the altered Revision.
2. THE API SHALL serve Sandbox_Ledger ids through the existing read routes unchanged, and SHALL answer `unknown_ledger` for an id found in neither schema.
3. THE Verification of a Sandbox_Ledger SHALL leave the real mirror and the real anchors unread and unwritten.

### S4: The role is confined

**User Story:** As the operator, I want the tamper role fenced in, so that no visitor can reach a real Ledger.

#### Acceptance Criteria

1. THE migration SHALL create the Sandbox_Schema, its Ledger tables without append-only triggers (the Tamper_Update must be possible), and the Tamper_Role with no password in the file.
2. THE migration SHALL grant the Tamper_Role `USAGE` on the Sandbox_Schema and `SELECT`, `UPDATE` on `sandbox.revisions` only, and SHALL revoke from it, and from `PUBLIC`, every right on the default schema.
3. IF the Tamper_Role runs `UPDATE`, `SELECT` or `DELETE` on any Real_Tables table, THEN Postgres SHALL refuse with a permission error.
4. THE migration SHALL be safe to apply twice and SHALL leave Real_Tables and their triggers unchanged.

### S5: Never anchored

**User Story:** As the operator, I want sandboxes kept out of Bitcoin, so that no public timestamp is wasted or misleading.

#### Acceptance Criteria

1. THE Sandbox_Service SHALL write no `outbox` row and no `anchors` row for a Sandbox_Ledger.
2. THE Anchor_Worker, the Digest loop and the mirror sync SHALL skip Sandbox_Ledgers, because the Catalog lists only Real_Tables Ledgers.
3. THE Sandbox_Schema SHALL contain no `outbox` and no `anchors` table.
4. WHEN a Sandbox_Ledger exists and one anchor pass has run, THE `anchors` table SHALL hold no row for it.

### S6: Rate limit

**User Story:** As the operator, I want a per-visitor cap, so that the demo cannot be used to fill the database.

#### Acceptance Criteria

1. THE Sandbox_Route SHALL allow at most 5 sandboxes per client IP in any rolling hour.
2. WHEN a client sends a 6th request within that hour, THE Sandbox_Route SHALL answer 429 with Error_Body code `sandbox_rate_limited` and create nothing.
3. THE Sandbox_Route SHALL take the client IP from the header that Render's proxy sets (named in the design after checking Render's documentation), and from the socket address when that header is absent.
4. THE rate limiter SHALL drop entries older than one hour so that its memory stays bounded.
5. WHEN the Sandbox_Url is unset, THE Sandbox_Route SHALL answer S8.3 before it counts the request.

### S7: Cleanup

**User Story:** As the operator, I want old sandboxes deleted, so that the database stays small.

#### Acceptance Criteria

1. THE API SHALL run a periodic task that deletes Sandbox_Ledgers older than 24 hours, at most 100 per pass, every 10 minutes.
2. THE Sandbox_Service SHALL decide age from a recorded creation time and an injected clock.
3. WHEN a pass runs, THE Sandbox_Service SHALL keep every Sandbox_Ledger younger than 24 hours.
4. IF a pass fails or panics, THEN THE task SHALL log the error code only and run again on schedule, as the existing loops do.

### S8: Configuration

**User Story:** As the operator, I want the feature off unless configured, so that a missing role breaks nothing else.

#### Acceptance Criteria

1. THE Config SHALL read the Sandbox_Url from `KYRBEIS_SANDBOX_DATABASE_URL`, treat an empty value as unset, and redact it in Debug output.
2. THE file `.env.example` SHALL list `KYRBEIS_SANDBOX_DATABASE_URL=` with an empty value, and the `.env.example` check in `tests/config.rs` SHALL expect it.
3. WHILE the Sandbox_Url is unset, THE Sandbox_Route SHALL answer 503 with code `sandbox_disabled` and change nothing, and every other route and loop SHALL behave as before.
4. THE Sandbox_Url SHALL be read only by the Config and the composition root `compose.rs`.

### S9: Deploy files and CI

**User Story:** As the operator, I want reproducible deploy and CI files, so that the live site and every push are built the same way.

#### Acceptance Criteria

1. THE `Dockerfile` SHALL build `kyrbeis-api` in release mode in a multi-stage build and start it as a non-root user listening on `0.0.0.0:8080`; THE `.dockerignore` SHALL exclude `target`, `node_modules`, `.git` and `.env*`.
2. THE `render.yaml` SHALL define one always-on Docker web service on the 0.5 CPU / 512 MB plan, with health check path `/health`.
3. THE `render.yaml` SHALL list `DATABASE_URL`, `KYRBEIS_SANDBOX_DATABASE_URL`, `KYRBEIS_API_TOKEN`, `KYRBEIS_MIRROR_REPO` and `KYRBEIS_MIRROR_TOKEN` with `sync: false`, and `KYRBEIS_CONSOLE_ORIGINS` the same way.
4. WHEN code is pushed or a pull request is opened, THE `ci.yml` SHALL run `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo nextest run --workspace` against a Postgres service container, `pnpm -r test` and `pnpm -r typecheck`.
5. THE `ci.yml` SHALL create the Tamper_Role password at run time from a random value and pass it only through the job environment, so the Sandbox_Url tests run.
6. NO Deploy_File SHALL contain a secret value, a database URL with credentials, or a token.

### NFR-1: Rules for all of the above

**User Story:** As a maintainer, I want the structure kept, so that the feature stays reviewable.

#### Acceptance Criteria

1. THE Sandbox_Service SHALL keep the layering: domain code has no I/O, application commands own the rules through ports, adapters (in `kyrbeis-pg`) implement the ports, and the API crate only wires.
2. THE Sandbox_Route handler SHALL call one Sandbox_Service command and contain no SQL.
3. THE feature SHALL keep every file at most 280 lines, and use one-line doc comments only where the reason is not obvious.
4. THE feature SHALL put no secret-looking value in any file, in line with `.kiro/steering/security.md`.
5. THE feature SHALL use the project vocabulary from `.kiro/steering/language.md`, and every claim SHALL say "without being detected" or "once confirmed" where it speaks of protection.
6. THE `POST /sandbox` response, which returns an id plus a fixed notice, SHALL be the one documented exception to API-1.6.

### Tests

Tests are in `skeleton/crates/kyrbeis-api/tests/sandbox.rs` unless stated. Each names its requirement ids in a `// proves` comment.

| Test | Proves |
| --- | --- |
| `sandbox_tamper_is_detected` | S1, S2, S3 |
| `sandbox_cannot_touch_real_ledgers` | S4 |
| `sandbox_is_never_anchored` | S5 |
| `sandbox_rate_limit_allows_five_then_429` | S6 |
| `sandbox_expired_ledgers_are_removed` | S7 |
| `sandbox_disabled_without_config` | S8.3 |
| `env_example_lists_every_variable_with_an_empty_value` (`tests/config.rs`, VARS gains the new name) | S8.2 |

S9 is checked by the "Final checks" task (file review and a grep for secret values), not by a test.

### Test-run rules for the tasks document

Run each task's tests once with the narrowest target (`cargo nextest run -p kyrbeis-api --test sandbox`). A run that returns -1 with no output is a timeout: start it once in the background, read the result and move on. No extra re-runs, no "show it failing" steps, no checkpoints that wait for the user. If a permission rule blocks a write, stop and tell the user the path and exact content. All workspace-wide checks go in one last task named "Final checks", and execution stops before it to report tasks done, tests per task with pass counts, timeouts without a result, and departures from the design.
