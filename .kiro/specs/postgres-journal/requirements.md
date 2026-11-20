# Requirements Document

## Introduction

This feature stores the journal in Postgres so a ledger survives restarts and runs on Neon. A new adapter crate, `kyrbeis-pg`, implements `JournalStore` and `DigestStore` from `kyrbeis-ledger` over sqlx, and keeps an outbox that a later anchoring worker reads. Anchoring, HTTP and the public mirror are out of scope.

The ports in `app/ports.rs` are the contract.

## Glossary

- **Pg_Crate**: `skeleton/crates/kyrbeis-pg`, with `migrations/0001_init.sql`.
- **Pg_Journal_Store**: `PgJournalStore`, the `JournalStore` implementation. **Pg_Digest_Store**: `PgDigestStore`, the `DigestStore` implementation.
- **Pg_Outbox**: `PgOutbox`, the reader of the `outbox` table.
- **Schema**: the tables of `0001_init.sql`.
- **Memory_Adapters**: the in-memory ports of `kyrbeis-ledger`, used as the reference behaviour.
- **Block_Position**: the pair (`first_seq`, `height`); the stored one is the next unused seq and height.
- **Test_Ledger**: a ledger id unique to one test.

## Requirements

### PGJ-1: Crate and layering

**User Story:** As a maintainer, I want the adapter apart from the core, so that the core stays free of Postgres.

#### Acceptance Criteria

1. THE Pg_Crate SHALL be a member of the Cargo workspace and depend on `kyrbeis-ledger`, `kyrbeis-hash`, `serde_json`, `tokio` and `sqlx` with the features `postgres`, `runtime-tokio`, `tls-rustls` and `migrate`.
2. THE `kyrbeis-ledger` crate SHALL contain no reference to Postgres or sqlx, and `kyrbeis-hash`, `kyrbeis-ledger`, `vectors.json`, `skeleton/packages` and `app/ports.rs` SHALL remain unchanged.
3. THE Pg_Crate SHALL use runtime queries with bound parameters and no compile-time `query!` macros, so that the crate builds without a database.
4. THE Pg_Crate SHALL keep every source file at or under 280 lines.

### PGJ-2: Configuration and secrets

**User Story:** As an operator, I want one setting, so that no secret enters the repository.

#### Acceptance Criteria

1. THE Pg_Crate SHALL read its connection setting only from `DATABASE_URL`.
2. THE repository SHALL contain no real connection string or secret.
3. THE file `skeleton/docker-compose.yml` SHALL define one `postgres:17` service for local tests only, with database `kyrbeis_test` and user and password read from environment variables that have obviously local defaults.
4. THE doc comment of `lib.rs` SHALL state how to start that service and run the tests.

### PGJ-3: Migration

**User Story:** As an operator, I want one call that prepares the database.

#### Acceptance Criteria

1. THE Pg_Crate SHALL expose `pub fn migrate(&PgPool)` that applies `migrations/0001_init.sql` through `sqlx::migrate!`.
2. WHEN `migrate` runs on an already migrated database, THE Pg_Crate SHALL succeed and change nothing.

### PGJ-4: Ledger, table and block schema

**User Story:** As an auditor, I want ledgers, tables and blocks stored with unique keys.

#### Acceptance Criteria

1. THE Schema SHALL hold `ledgers(id text primary key, created_at)` and `tables(ledger_id, name)` with a unique key on (`ledger_id`, `name`).
2. THE Schema SHALL hold `blocks(ledger_id, height bigint, first_seq bigint, last_seq bigint, committed_at)` with a unique key on (`ledger_id`, `height`).

### PGJ-5: Revision schema

**User Story:** As an auditor, I want revisions stored exactly as hashed.

#### Acceptance Criteria

1. THE Schema SHALL hold `revisions(ledger_id, seq bigint, block_height bigint, table_name text, document_id text, version bigint, deleted boolean, canonical_bytes bytea, leaf_hash bytea)`.
2. THE Schema SHALL enforce unique keys on (`ledger_id`, `seq`) and on (`ledger_id`, `table_name`, `document_id`, `version`).
3. THE Pg_Journal_Store SHALL store `canonical_bytes` and `leaf_hash` exactly as given, and SHALL never re-serialise or recompute them.
4. FOR ALL `RevisionRecord` values, storing then reading SHALL return an equal record (round-trip property).

### PGJ-6: Digest and outbox schema

**User Story:** As an anchoring worker, I want digests and pending events in tables.

#### Acceptance Criteria

1. THE Schema SHALL hold `digests(id text primary key, ledger_id, tip_seq, tree_size, root bytea, issued_at text)` with a unique key on (`ledger_id`, `tree_size`).
2. THE Schema SHALL hold `outbox(id bigserial, ledger_id, kind text, payload jsonb, created_at, acked_at)` where `acked_at` may be null.

### PGJ-7: Append-only triggers

**User Story:** As an auditor, I want ordinary SQL edits to stored history refused.

#### Acceptance Criteria

1. IF an UPDATE or DELETE targets `revisions`, `blocks`, `digests` or `tables`, THEN THE Schema SHALL reject it through a trigger.
2. IF an UPDATE of `outbox` changes any column other than `acked_at`, or sets `acked_at` when it is already set, THEN THE Schema SHALL reject it through a trigger.
3. IF a DELETE targets `outbox`, THEN THE Schema SHALL reject it through a trigger.

### PGJ-8: Honest limit

**User Story:** As a reader, I want the limit of the triggers stated.

#### Acceptance Criteria

1. THE Pg_Crate documentation SHALL state that the triggers give append-only storage that helps detect tampering, and that a database superuser can disable them.
2. THE Pg_Crate documentation SHALL state that such tampering is found by verification against digests and, once confirmed, anchors.

### PGJ-9: Append block

**User Story:** As a developer, I want a block stored all or nothing under concurrent writers.

#### Acceptance Criteria

1. WHEN `append_block` or `DigestStore.save` is called, THE Pg_Crate SHALL run it in one transaction whose first statement is `pg_advisory_xact_lock` on a stable 64-bit key derived from the ledger id.
2. WHEN `append_block` holds the lock and the block's Block_Position equals the stored one, THE Pg_Journal_Store SHALL insert the block, its revisions and its events as outbox rows in that transaction.
3. IF any statement of that transaction fails, THEN THE Pg_Crate SHALL roll back every row of the call and return an error.
4. IF the ledger does not exist, THEN THE Pg_Journal_Store SHALL return `AppError::UnknownLedger` and insert no rows.

### PGJ-10: Stale block

**User Story:** As a developer, I want a block placed at the wrong position refused.

#### Acceptance Criteria

1. IF `block.first_seq` differs from the stored next seq, or `block.height` differs from the stored next height, THEN THE Pg_Journal_Store SHALL return `AppError::Journal(JournalError::VersionConflict)` (HTTP 409 `version_conflict`, T6) and store nothing; the memory adapter returns the same.

### PGJ-11: Tip and revision reads

**User Story:** As a caller, I want a restart to give back the same ledger.

#### Acceptance Criteria

1. WHEN `load_tip` is called, THE Pg_Journal_Store SHALL rebuild the tip with `LedgerTip::restore` from the stored tables, the revisions in seq order and the stored next height.
2. IF the ledger does not exist, THEN `load_tip` SHALL return `AppError::UnknownLedger`.
3. WHEN `revisions(range)` is called, THE Pg_Journal_Store SHALL return the records with seq in the half-open range `[start, end)`, ascending, omitting seqs that do not exist, and an empty list if `start >= end`.
4. THE read methods SHALL write no row.

### PGJ-12: Ledger and table creation

**User Story:** As a developer, I want ledgers and tables stored with their events.

#### Acceptance Criteria

1. WHEN `create_ledger` succeeds, THE Pg_Journal_Store SHALL store one ledger row; IF it exists, THEN it SHALL return `AppError::Store` and store nothing.
2. WHEN `create_table` succeeds, THE Pg_Journal_Store SHALL store the table and its events as outbox rows in one transaction; IF the table exists, THEN it SHALL return `AppError::Store` and store nothing.

### PGJ-13: Digest save

**User Story:** As an auditor, I want a digest stored with its event, or not at all.

#### Acceptance Criteria

1. WHEN `save` succeeds, THE Pg_Digest_Store SHALL store the digest and its events as outbox rows in one transaction.
2. IF the (`ledger_id`, `tree_size`) pair is already stored, THEN THE Pg_Digest_Store SHALL return `AppError::DigestExists` (HTTP 409 `digest_exists`) and leave no new digest row and no new outbox row; the memory adapter returns the same.
3. WHEN `list` is called, THE Pg_Digest_Store SHALL return the ledger's digests in ascending `tree_size`; WHEN `get` is called for an unknown id, THE Pg_Digest_Store SHALL return `None`.

### PGJ-14: Outbox events

**User Story:** As an anchoring worker, I want events as plain JSON.

#### Acceptance Criteria

1. THE Pg_Outbox SHALL store each `JournalEvent` with `kind` equal to the variant name and `payload` equal to its fields as JSON, with every hash as lowercase hex.
2. FOR ALL `JournalEvent` values, encoding then decoding SHALL return an equal event (round-trip property).
3. THE Pg_Outbox SHALL store the events of one call in given order.

### PGJ-15: Outbox polling

**User Story:** As an anchoring worker, I want to read pending events once.

#### Acceptance Criteria

1. WHEN `poll(kind, limit)` is called, THE Pg_Outbox SHALL return at most `limit` events of that kind with `acked_at` unset, by id ascending, each with its id.
2. IF `limit` is 0, THEN THE Pg_Outbox SHALL return an empty list.
3. WHEN `ack(id)` is called, THE Pg_Outbox SHALL set `acked_at` and `poll` SHALL no longer return that event.
4. WHEN `ack` is called again for an acknowledged id, THE Pg_Outbox SHALL succeed and leave `acked_at` unchanged.

### PGJ-16: Error mapping

**User Story:** As an operator, I want errors without secrets.

#### Acceptance Criteria

1. IF a database call fails, THEN THE Pg_Crate SHALL return `AppError::Store` with a short fixed message.
2. THE `AppError::Store` text SHALL contain no SQL text and no connection string.

### PGJ-17: Test setup

**User Story:** As a contributor, I want tests that pass without a database.

#### Acceptance Criteria

1. THE tests SHALL be written before the code they test.
2. THE integration tests in `kyrbeis-pg/tests` SHALL each use a fresh Test_Ledger.
3. IF `DATABASE_URL` is not set, THEN each integration test SHALL print "skipped: DATABASE_URL not set" and return.
4. THE property tests SHALL carry a `// proves PGJ-n` comment and keep seeds in `tests/regressions/`.

### PGJ-18: Equivalence with memory

**User Story:** As a maintainer, I want Postgres to match the reference.

#### Acceptance Criteria

1. THE test suite SHALL commit blocks through the app handlers on the Pg_Journal_Store and compare `load_tip` with the tip built by the same commands on the Memory_Adapters (proves PGJ-11).
2. FOR ALL generated sequences of valid and invalid blocks, applying them to the Memory_Adapters and to the Pg_Journal_Store SHALL give equal results, equal revisions and equal `load_tip`, over a seeded run of 32 cases (proves PGJ-9, PGJ-11).

### PGJ-19: Concurrency and staleness tests

**User Story:** As a maintainer, I want races and stale blocks proven.

#### Acceptance Criteria

1. THE test suite SHALL run two tasks that each commit 25 single-write blocks to one ledger at the same time, and check the seqs are exactly 0 to 49 and the heights exactly 0 to 49 (proves PGJ-9).
2. THE test suite SHALL submit a block with a behind `first_seq` and a block with a behind `height`, and check each is rejected with nothing written (proves PGJ-10).

### PGJ-20: Storage rule tests

**User Story:** As a maintainer, I want the append-only rules and atomicity proven.

#### Acceptance Criteria

1. THE test suite SHALL check that UPDATE and DELETE on `revisions`, `blocks`, `digests` and `tables` fail, and that a second update of `outbox.acked_at` fails (proves PGJ-7).
2. THE test suite SHALL save a digest with an already used `tree_size` and check the call fails and no outbox row is added (proves PGJ-13).
3. THE test suite SHALL check that `poll` returns `DigestCreated` after `issue_digest`, that `ack` hides it and that a second `ack` changes nothing (proves PGJ-15).
4. THE test suite SHALL check that `prove_inclusion` and `prove_consistency` over the Pg_Journal_Store verify with `verify_inclusion` and `verify_consistency` (proves PGJ-11).
