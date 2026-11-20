# Design Document

## Overview

`kyrbeis-pg` implements the `JournalStore` and `DigestStore` ports of `kyrbeis-ledger` over sqlx and Postgres, and reads the outbox for a later anchoring worker. The ports in `app/ports.rs` are the contract and do not change. Nothing in `kyrbeis-hash`, `kyrbeis-ledger`, `vectors.json` or `skeleton/packages` changes (PGJ-1).

The Memory_Adapters are the reference. Each method gives the same results and error messages as its memory twin, and adds one transaction per write, a per-ledger advisory lock, and append-only triggers.

Decisions:

- **No counter row.** The next seq and height are derived from `blocks` inside the locked transaction. A counter would need UPDATEs, which the Schema forbids (PGJ-7).
- **Runtime queries only**, with bound parameters (PGJ-1.3).
- **Hashes are opaque bytes.** The adapter stores `canonical_bytes` and `leaf_hash` as given and never hashes revisions (PGJ-5.3). Its only hash is the lock key.
- **Events are rows.** The outbox row is written in the transaction that writes its data, so one exists if and only if the other does.

## Architecture

The crate is an outer adapter. It depends inward on `kyrbeis-ledger` through ports and domain types. A later composition root (`kyrbeis-api/src/compose.rs`) is the only code that builds a pool.

```mermaid
flowchart LR
  H[ledger handlers] -->|JournalStore, DigestStore| PG[kyrbeis-pg]
  W[anchoring worker, later] -->|poll, ack| OB[PgOutbox]
  PG --> POOL[(PgPool)]
  OB --> POOL
  POOL --> DB[(Postgres)]
```

### Module layout

Each file is at most 280 lines (PGJ-1.4).

| File | Responsibility |
|---|---|
| `lib.rs` | Crate docs (local start, honest limit), `connect`, `migrate`, re-exports. |
| `error.rs` | `store_err`, the one place sqlx errors become `AppError::Store`. |
| `lock.rs` | `lock_key` and `begin_locked`. |
| `journal.rs` | `PgJournalStore` impl: ledger, table and read methods. |
| `block.rs` | The `append_block` transaction body. |
| `digests.rs` | `PgDigestStore` impl. |
| `outbox.rs` | `PgOutbox`, `OutboxEvent`, `poll`, `ack`, and `insert_events` shared by the stores. |
| `events.rs` | Pure `encode_event` and `decode_event`. |
| `rows.rs` | Pure row to domain mapping and checked `u64` and `i64` conversion. |
| `hex.rs` | Lowercase hex for 32-byte hashes (about 20 lines, avoids a dependency). |
| `migrations/0001_init.sql` | Tables, keys, triggers. |

`events.rs`, `rows.rs`, `hex.rs` and `lock_key` have no IO, so property tests reach them without a database.

**Requirement gap:** the lock key needs plain SHA-256, and `kyrbeis-hash` exports only leaf, node and empty-root hashes. The crate therefore adds `sha2` (allowed by the tech rule). PGJ-1.1 should list it. `proptest` and the ledger's memory adapters are dev-only needs.

## Components and Interfaces

### Pool and transactions (PGJ-2, PGJ-3, PGJ-9)

```rust
pub async fn connect() -> Result<PgPool, AppError>;          // DATABASE_URL only
pub async fn migrate(pool: &PgPool) -> Result<(), AppError>; // sqlx::migrate!("./migrations")
```

`migrate` is async because sqlx is; PGJ-3 writes `pub fn` loosely. sqlx records applied migrations, so a second run changes nothing (PGJ-3.2).

Each store holds a cloned `PgPool` and nothing else. Every locking write goes through one helper:

```rust
async fn begin_locked(pool: &PgPool, ledger: &LedgerId) -> Result<Transaction<'static, Postgres>, AppError> {
    let mut tx = pool.begin().await.map_err(store_err)?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key(ledger)).execute(&mut *tx).await.map_err(store_err)?;
    Ok(tx)
}
```

The lock is the first statement (PGJ-9.1). It releases at commit or rollback. An early `?` drops the transaction, which rolls back, so PGJ-9.3 needs no cleanup code. Writers to one ledger queue on the lock; other ledgers do not wait.

### Advisory lock key

```rust
fn lock_key(ledger: &LedgerId) -> i64 {
    let d = Sha256::digest(ledger.as_str().as_bytes());
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[..8]);       // first 8 bytes
    i64::from_be_bytes(b)
}
```

The key is a pure function of the id, so it is the same in every process and after restarts. `DefaultHasher` (unstable between releases) and Postgres `hashtext` (may change between major versions) are rejected. A 64-bit collision makes two ledgers share a lock, which costs throughput only. A known-answer unit test pins it.

### `PgJournalStore` (PGJ-9 to PGJ-12)

**`create_ledger`**: `INSERT INTO ledgers (id) VALUES ($1) ON CONFLICT DO NOTHING`. Zero rows affected returns `Store("ledger already exists")`.

**`load_tip`**: a read-only `REPEATABLE READ` transaction, so all reads share one snapshot; no lock, no writes (PGJ-11.4).

```sql
SELECT 1 FROM ledgers WHERE id = $1;            -- none: UnknownLedger
SELECT name FROM tables WHERE ledger_id = $1;
SELECT seq, table_name, document_id, version, deleted, canonical_bytes, leaf_hash
  FROM revisions WHERE ledger_id = $1 ORDER BY seq;
SELECT COALESCE(MAX(height) + 1, 0) FROM blocks WHERE ledger_id = $1;
```

Rows map through `rows.rs`, then `LedgerTip::restore(id, tables, &revisions, next_height)` (PGJ-11.1). Loading the whole journal is linear; a cache would change the port and is out of scope.

**`create_table`**: one transaction, no advisory lock, since the unique key is the guard. Check the ledger exists (`UnknownLedger` otherwise), then `INSERT INTO tables (ledger_id, name) VALUES ($1,$2) ON CONFLICT DO NOTHING`. Zero rows returns `Store("table already stored")`. Then `insert_events`, commit (PGJ-12.2).

**`append_block`** (`block.rs`), after `begin_locked`:

1. `SELECT 1 FROM ledgers WHERE id = $1`; none returns `UnknownLedger` (PGJ-9.4).
2. `SELECT COALESCE(MAX(last_seq) + 1, 0), COALESCE(MAX(height) + 1, 0) FROM blocks WHERE ledger_id = $1`.
3. If `first_seq` or `height` differs, return `Journal(VersionConflict)`; nothing was written (PGJ-10.1, T6).
4. Insert the block row, each revision with `block_height = block.height` in seq order, then `insert_events`. One statement per revision; `UNNEST` batching is a later change if needed.
5. Commit.

Deriving position from `blocks` is sound because a block and its revisions are written together and never edited. Revisions carry a composite foreign key to `blocks (ledger_id, height)`.

**`revisions(range)`**: `... WHERE ledger_id = $1 AND seq >= $2 AND seq < $3 ORDER BY seq`. Empty or inverted ranges return an empty list without a query (PGJ-11.3). A missing ledger returns `UnknownLedger`, like the memory twin.

### `PgDigestStore` (PGJ-13)

**`save`**: `begin_locked`, then `INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) VALUES (...) ON CONFLICT (ledger_id, tree_size) DO NOTHING`. Zero rows (a digest at that `tree_size` exists) returns `DigestExists` before any outbox insert, and the dropped transaction leaves no row (PGJ-13.2). Otherwise `insert_events`, commit. A missing ledger breaks the foreign key and maps to `Store`; the memory twin does not check, so no `UnknownLedger` is promised.

**`list`**: `WHERE ledger_id = $1 ORDER BY tree_size`. **`get`**: `WHERE ledger_id = $1 AND id = $2` with `fetch_optional` (PGJ-13.3).

### `PgOutbox` (PGJ-14, PGJ-15)

```rust
pub struct OutboxEvent { pub id: i64, pub event: JournalEvent }
impl PgOutbox {
    pub async fn poll(&self, kind: &str, limit: u32) -> Result<Vec<OutboxEvent>, AppError>;
    pub async fn ack(&self, id: i64) -> Result<(), AppError>;
}
```

`poll` returns early for `limit == 0`; otherwise `SELECT id, kind, payload::text FROM outbox WHERE kind = $1 AND acked_at IS NULL ORDER BY id LIMIT $2`.

`ack` runs `UPDATE outbox SET acked_at = now() WHERE id = $1 AND acked_at IS NULL`. The filter makes a repeat ack match zero rows, so the trigger never sees a second set and the call still succeeds (PGJ-15.4). An unknown id is a no-op success; PGJ-15 does not ask for an error.

`insert_events` loops `INSERT INTO outbox (ledger_id, kind, payload) VALUES ($1,$2,$3::jsonb)` in slice order, so `bigserial` ids follow the given order (PGJ-14.3). The sqlx `json` feature is not in PGJ-1.1, so payloads bind as text with a `::jsonb` cast and read back as `payload::text`.

### Event encoding (PGJ-14)

`kind` is the variant name. `payload` is a flat object of the variant's fields: integers as JSON numbers, identifiers as strings, hashes as 64 lowercase hex characters.

| Variant | Payload |
|---|---|
| `TableCreated` | `{"table"}` |
| `BlockCommitted` | `{"height","first_seq","last_seq"}` |
| `RevisionAppended` | `{"seq","table","document_id","version","leaf_hash"}` |
| `DigestCreated` | `{"tip_seq","tree_size","root","issued_at"}` |

`encode_event(&JournalEvent) -> (&'static str, String)` and `decode_event(kind, &str) -> Result<JournalEvent, AppError>`. Decoding rejects unknown kinds, missing fields, bad hex length, and ids that fail `TableName::new` or `DocumentId::new`, all with `Store("bad outbox event")`.

## Data Models

### Schema (`0001_init.sql`)

```sql
CREATE TABLE ledgers   (id text PRIMARY KEY, created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE tables    (ledger_id text NOT NULL REFERENCES ledgers(id), name text NOT NULL,
                        UNIQUE (ledger_id, name));
CREATE TABLE blocks    (ledger_id text NOT NULL REFERENCES ledgers(id), height bigint NOT NULL,
                        first_seq bigint NOT NULL, last_seq bigint NOT NULL,
                        committed_at timestamptz NOT NULL DEFAULT now(), UNIQUE (ledger_id, height));
CREATE TABLE revisions (ledger_id text NOT NULL, seq bigint NOT NULL, block_height bigint NOT NULL,
                        table_name text NOT NULL, document_id text NOT NULL, version bigint NOT NULL,
                        deleted boolean NOT NULL, canonical_bytes bytea NOT NULL, leaf_hash bytea NOT NULL,
                        UNIQUE (ledger_id, seq),
                        UNIQUE (ledger_id, table_name, document_id, version),
                        FOREIGN KEY (ledger_id, block_height) REFERENCES blocks (ledger_id, height),
                        CHECK (octet_length(leaf_hash) = 32));
CREATE TABLE digests   (id text PRIMARY KEY, ledger_id text NOT NULL REFERENCES ledgers(id),
                        tip_seq bigint NOT NULL, tree_size bigint NOT NULL, root bytea NOT NULL,
                        issued_at text NOT NULL, UNIQUE (ledger_id, tree_size),
                        CHECK (octet_length(root) = 32));
CREATE TABLE outbox    (id bigserial PRIMARY KEY, ledger_id text NOT NULL REFERENCES ledgers(id),
                        kind text NOT NULL, payload jsonb NOT NULL,
                        created_at timestamptz NOT NULL DEFAULT now(), acked_at timestamptz);
CREATE INDEX outbox_pending ON outbox (kind, id) WHERE acked_at IS NULL;
```

`issued_at` is `text` so the port's RFC 3339 string round-trips byte for byte. `deleted` sits beside the hashed bytes, as in `RevisionRecord`.

### Triggers (PGJ-7)

```sql
CREATE FUNCTION reject_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN RAISE EXCEPTION 'append-only table'; END $$;
CREATE TRIGGER revisions_append_only BEFORE UPDATE OR DELETE ON revisions
  FOR EACH ROW EXECUTE FUNCTION reject_change();   -- same for blocks, digests, tables

CREATE FUNCTION outbox_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF TG_OP = 'DELETE' THEN RAISE EXCEPTION 'outbox rows are not deleted'; END IF;
  IF OLD.acked_at IS NOT NULL OR NEW.acked_at IS NULL
     OR (to_jsonb(NEW) - 'acked_at') IS DISTINCT FROM (to_jsonb(OLD) - 'acked_at') THEN
    RAISE EXCEPTION 'outbox rows only gain acked_at once';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER outbox_guard BEFORE UPDATE OR DELETE ON outbox
  FOR EACH ROW EXECUTE FUNCTION outbox_guard();
```

The outbox rule compares the whole row minus `acked_at`, so a column added later is covered without editing the trigger. `BEFORE TRUNCATE` statement triggers on the same tables go beyond PGJ-7 and close the bulk-delete route for ordinary roles. `ledgers` has no trigger; PGJ-7 does not list it.

### Honest limit (PGJ-8)

The triggers make ordinary SQL edits fail. They do not protect against a superuser or table owner, who can disable a trigger, edit rows, and re-enable it. `lib.rs` says so, and says such tampering is found by verification against stored digests and, once confirmed, anchors. The docs use "helps detect" and "without being detected", never "prevents" or "immutable".

### Row to domain mapping (`rows.rs`)

| Column | Domain | Rule |
|---|---|---|
| bigint seq, height, version, tree_size, tip_seq | `u64` newtypes | `u64::try_from`; negative returns `Store("bad stored row")` |
| `u64` to bind | bigint | `i64::try_from`; overflow returns `Store("value out of range")` |
| `leaf_hash`, `root` | `Hash` (`[u8; 32]`) | `try_into`; wrong length returns `Store("bad stored row")` |
| `table_name`, `name` | `TableName` | `TableName::new`; failure returns `Store("bad stored row")` |
| `document_id` | `DocumentId` | `DocumentId::new` |
| `canonical_bytes` | `Vec<u8>` | unchanged |

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Triggers, atomicity and polling are database behaviour and are covered by concrete examples. Properties cover the pure mapping and encoding code and equivalence with the memory reference.

### Property 1: Revision storage round trip

For any valid `RevisionRecord` in any ledger, appending it in a block and reading it back through `revisions` returns an equal record, with `canonical_bytes` and `leaf_hash` unchanged.

**Validates: Requirements PGJ-5.3, PGJ-5.4**

### Property 2: Event encoding round trip

For any `JournalEvent`, `decode_event(encode_event(e))` equals `e`, and every hash in the payload is 64 lowercase hex characters.

**Validates: Requirements PGJ-14.1, PGJ-14.2**

### Property 3: Equivalence with the memory adapters

For any generated sequence of valid and invalid write blocks, running it through the app handlers on `PgJournalStore` and on `MemoryJournalStore` gives equal results per step, equal revisions, and an equal `load_tip`.

**Validates: Requirements PGJ-9.2, PGJ-11.1, PGJ-18.1, PGJ-18.2**

### Property 4: Revision range reads

For any stored journal and any range `start..end`, including empty and out-of-range ones, `revisions` returns exactly the stored records with `start <= seq < end`, ascending.

**Validates: Requirements PGJ-11.3**

### Property 5: Outbox order and acknowledgement

For any batch of events stored in one call, `poll` per kind returns them in stored order with ascending ids and at most `limit` items, and after `ack` of an id `poll` omits it while a second `ack` leaves `acked_at` unchanged.

**Validates: Requirements PGJ-14.3, PGJ-15.1, PGJ-15.3, PGJ-15.4**

### Property 6: Lock key depends only on the ledger id

For any ledger id, `lock_key` equals the big-endian `i64` of the first 8 bytes of its SHA-256, so equal ids always give equal keys.

**Validates: Requirements PGJ-9.1**

Examples, not properties: concurrency and stale blocks (PGJ-19), trigger refusal and duplicate-digest atomicity (PGJ-20.1, 20.2), proofs over Postgres (PGJ-20.4), migration idempotence (PGJ-3.2), error text (PGJ-16).

## Error Handling

```rust
pub(crate) fn store_err(_: sqlx::Error) -> AppError { AppError::Store("database error".into()) }
```

It drops the sqlx error on purpose, because those errors can carry SQL text, constraint names or connection details (PGJ-16). All other messages are fixed strings: `"ledger already exists"`, `"table already stored"`, `"bad stored row"`, `"bad outbox event"`, `"value out of range"`. The first two match the memory adapters. A stale block is `Journal(VersionConflict)` and a repeated digest size is `DigestExists` in both stores.

Expected conflicts use `ON CONFLICT DO NOTHING` plus `rows_affected()`, not error-code parsing, so a conflict never aborts the transaction and the outcome is deterministic. `JournalError` never reaches this crate; handlers raise it before the store call.

## Testing Strategy

Tests are written before the code they test (PGJ-17.1). Property tests carry `// proves PGJ-n` and keep seeds in `tests/regressions/` through proptest's `FileFailurePersistence::Direct`. A real bug found this way gets a bugfix spec.

```
skeleton/docker-compose.yml
skeleton/crates/kyrbeis-pg/tests/
  common/mod.rs      shared helper
  regressions/       one seed file per test binary
  migration.rs       PGJ-3
  triggers.rs        PGJ-7, PGJ-20.1
  journal_store.rs   PGJ-9 to PGJ-12, PGJ-19
  digest_outbox.rs   PGJ-13 to PGJ-15, PGJ-20.2, PGJ-20.3
  equivalence.rs     PGJ-18 (Property 3)
  proofs.rs          PGJ-20.4
  props_pure.rs      Properties 2, 6 and the mapping half of 1; no database
```

**Shared helper** (`tests/common/mod.rs`):

- `test_pool() -> Option<PgPool>` returns `None` after printing `skipped: DATABASE_URL not set` when the variable is unset. Each test starts with `let Some(pool) = test_pool().await else { return };` (PGJ-17.3). Otherwise it connects and runs `migrate`.
- `fresh_ledger() -> LedgerId` builds an id from a process-wide counter, the process id and a start timestamp, so parallel tests and repeat runs never share a ledger (PGJ-17.2). Tests never truncate; the triggers forbid it.
- Shared generators for `DocumentWrite` sequences.

**Seeds and case counts.** Database properties (1 database half, 3) run 32 cases from a `TestRunner` with a fixed 32-byte ChaCha seed (`TestRng::from_seed`), so runs repeat (PGJ-18.2). Async work runs on a tokio runtime built in the test and driven by `block_on`; the proptest closure stays synchronous. Pure properties (2, 4 where it uses a fake, 6) run 256 cases, as the testing rule asks.

**Concurrency test** (PGJ-19.1): two `tokio::spawn` tasks, each with a clone of the store, commit 25 single-write blocks. A block built from a stale `load_tip` is refused with `VersionConflict`; the task retries within a fixed bound. The test asserts seqs and heights are exactly `0..50`.

**Trigger tests** run raw `UPDATE`, `DELETE` and `TRUNCATE` and assert an error for each protected table, and that `outbox.acked_at` accepts one set and rejects a second.

**Local database.** `skeleton/docker-compose.yml`:

```yaml
services:
  postgres:
    image: postgres:17
    environment:
      POSTGRES_DB: kyrbeis_test
      POSTGRES_USER: ${KYRBEIS_PG_USER:-kyrbeis}
      POSTGRES_PASSWORD: ${KYRBEIS_PG_PASSWORD:-kyrbeis_local_only}
    ports: ["127.0.0.1:5433:5432"]
    tmpfs: [/var/lib/postgresql/data]
```

It binds loopback only and keeps no state on disk. The default password is a placeholder for a throwaway container. The `lib.rs` doc comment says how to start it and what `DATABASE_URL` to export, using local values only (PGJ-2.3, 2.4).

A run with `DATABASE_URL` unset passes but proves nothing about Postgres. The verifying run must set it, and the final report says whether it did.
