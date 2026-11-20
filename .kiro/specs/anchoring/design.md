# Design Document

## Overview

Three pieces: `kyrbeis-ots` (OTS parser, verifier, `Calendar` trait, HTTPS client), `kyrbeis-anchoring` (state machine, ports, worker, memory adapters) and new files in `kyrbeis-pg`. The requirements say what must hold (ANC-n); this document says how.

Nothing in `kyrbeis-hash`, `kyrbeis-ledger`, `skeleton/vectors/vectors.json` or `skeleton/packages` changes (ANC-1.5). The `skeleton/crates/*` workspace glob picks up the new crates, so the root `Cargo.toml` is untouched (ANC-1.6).

## Checked facts about the existing code

| Question | Finding | Consequence |
|---|---|---|
| Does `JournalEvent::DigestCreated` carry the ledger id and digest id? | **No.** It is `DigestCreated { digest: Digest }`. The payload holds `tip_seq`, `tree_size`, `root`, `issued_at` (`events.rs`). | The worker cannot learn ledger or digest id from the event alone. |
| Where are they? | `outbox` has a `ledger_id` column; `digests` has `id`, `ledger_id` and `UNIQUE (ledger_id, tree_size)`. `PgOutbox::poll` drops `ledger_id`. | `outbox.ledger_id` plus `payload.tree_size` selects exactly one `digests` row. |
| Shape of poll and ack | `PgOutbox::poll(kind: &str, limit: u32) -> Vec<OutboxEvent>`, ordered by id, unacknowledged only. `ack(id: i64)` is idempotent. Both return `AppError`. | Anchoring mirrors this shape in its own port. |
| Is there an outbox port in `kyrbeis-ledger`? | **No.** `PgOutbox` is a concrete type; `MemoryDigestStore` keeps a plain `Vec<JournalEvent>`. | The port is defined in `kyrbeis-anchoring`. |
| Version conflict error | `AppError` has no conflict variant, and `AppError::Journal(JournalError::VersionConflict)` exists. | Reused for ANC-12.3 and ANC-14.2. |
| Clock | `Clock::now() -> String` (RFC 3339 UTC); the only impl is a counter that wraps daily. | Reused as the port; a pure parser gives epoch seconds; tests use a new `ManualClock`. |

## Decisions that amend or extend the requirements

1. **ANC-1.1 needs `kyrbeis-ots` as a third dependency.** ANC-10.6 puts `Calendar` in the Ots_Crate, and ANC-5.1 needs the Domain to run the OTS verifier, which also lives there. Both force `kyrbeis-anchoring -> kyrbeis-ots`. To keep the Domain free of HTTP, `reqwest` sits behind an `http` cargo feature that is off for anchoring and on in the composition root. `kyrbeis-ots` has no workspace dependency.
2. **ANC-1.4 needs two things beyond "new files".** `kyrbeis-pg/Cargo.toml` must add `kyrbeis-anchoring` (the store implements its port), and a second new file `anchor_outbox.rs` supplies the real outbox of ANC-11.1, since the join in the table above is Postgres-specific. ANC-14 does not mention it. If the extra file is unwanted, drop `PgAnchorOutbox` and defer it to the composition spec; the worker is unaffected.
3. **`BitcoinHeaders::header(height)` returns both merkle root and block hash.** ANC-5.5 stores a block hash, and the glossary says the port returns only the merkle root. The merkle root is in the raw 80-byte header byte order, which is the order OTS attests.
4. **Extra `Anchor_Store` method `last_submitted_at(ledger)`.** ANC-7 needs the last submission time across restarts. ANC-12.1 lists three methods and does not exclude a fourth.
5. **No `list_requested` method.** Requested anchors stay unacknowledged (ANC-11.3), so the next poll returns them and submission candidates come from the polled work. Limit: `poll_limit` bounds a backlog held back by the gap; the crate docs say so.
6. **"Log the error" (ANC-11.3) becomes `TickReport.errors`.** The worker has no logging port; the caller logs the report.

## Architecture

```mermaid
flowchart LR
  W[app::worker] --> D[domain state machine]
  W --> P[ports]
  D -->|pure verify| OTS[kyrbeis-ots]
  P -.-> MEM[app::memory]
  P -.-> PG[kyrbeis-pg anchor store, outbox]
  P -.-> HTTP[ots CalendarClient]
  P -.-> HDR[kyrbeis-btc-headers, later]
```

The Domain and the OTS parser are pure, the worker depends on traits, adapters point inward, and only the future `compose.rs` wires them.

## Components and Interfaces

### kyrbeis-ots

Depends on `sha2`; `reqwest` (rustls, no default features) and `tokio` under feature `http`. No openssl (checked by `cargo tree -i openssl` in the test plan).

```rust
pub struct Proof { pub digest: [u8; 32], pub tree: Node }
pub enum Node { Attest(Attestation), Step { op: Op, next: Box<Node> }, Fork(Vec<Node>) }
pub enum Op { Sha256, Append(Vec<u8>), Prepend(Vec<u8>) }
pub enum Attestation { Pending { url: String }, Bitcoin { height: u64 } }
pub struct Receipt { pub calendar: String, pub bytes: Vec<u8> }   // verbatim calendar response
pub struct Reached { pub attestation: Attestation, pub message: Vec<u8> }

pub fn parse(bytes: &[u8]) -> Result<Proof, OtsError>;        // ANC-8
pub fn serialize(p: &Proof) -> Vec<u8>;
pub fn verify(p: &Proof, root: &[u8; 32]) -> Result<Vec<Reached>, OtsError>; // ANC-9
pub trait Calendar {                                          // ANC-10.6
    async fn submit(&self, root: &[u8; 32]) -> Result<Vec<Receipt>, OtsError>;
    async fn upgrade(&self, root: &[u8; 32], r: &Receipt) -> Result<Option<Vec<u8>>, OtsError>;
}
```

`Fork` is the OTS branching form (`0xff` introduces every child but the last). Wire constants follow the python-opentimestamps serialization: tags `0x08` sha256, `0xf0` append, `0xf1` prepend, `0x00` attestation, Bitcoin tag `05 88 96 0d 73 d7 19 01`, pending tag `83 df e3 0d 2e f9 0c 8e`. The Fixtures confirm these bytes before any code relies on them. The parser counts depth, operations and bytes as it reads, so ANC-8.4 limits fail early.

`Receipt` holds the calendar's raw timestamp fragment, which starts at the submitted root and ends in a pending leaf. `CalendarClient::upgrade` parses the fragment, runs it to the pending leaf's message (the commitment), requests that commitment from the calendar, grafts the answer in place of the leaf, and returns the serialized detached proof. It returns bytes only; it never claims confirmation (ANC-10.4). ANC-10.5 limits are constructor arguments read through a bounded stream.

### kyrbeis-anchoring domain (pure)

```rust
pub struct Anchor { pub digest_id: DigestId, pub ledger: LedgerId, pub root: Hash,
    pub state: AnchorState, pub version: u64, pub attempts: u32,
    pub requested_at: u64, pub submitted_at: Option<u64>, pub last_error: Option<String> }
pub enum AnchorState { Requested, Pending { receipts: Vec<Receipt> },
    Confirmed { bitcoin_height: u64, bitcoin_block_hash: Hash, proof_bytes: Vec<u8> },
    Failed { reason: String } }
pub struct BlockHeader { pub merkle_root: Hash, pub block_hash: Hash }
pub struct RetryBudget { pub max_attempts: u32, pub max_age_secs: u64 }
```

Commands consume `&Anchor` and return `Result<(Anchor, AnchorEvent), AnchorError>`. A rejected command returns an error and the caller still owns the unchanged value (ANC-2.5, ANC-4.1). Each success adds one to `version`.

| Command | Inputs | Notes |
|---|---|---|
| `request(work, now)` | `DigestWork`, epoch seconds | version 0, `Requested` |
| `record_submission(a, SubmissionResult{root, receipts}, now)` | | root check (ANC-3.2); sets `submitted_at` |
| `upgrade(a, UpgradeResult{root, proof_bytes}, headers: &BTreeMap<u64, BlockHeader>)` | | parse, `ots::verify`, then compare every Bitcoin attestation's message with `headers`; the lowest matching height wins (ANC-5.1, 5.2, 5.5) |
| `record_attempt_failure(a, error)` | | adds one attempt (ANC-6.4); no event |
| `mark_failed(a, budget, now)` | | allowed only when `attempts >= max_attempts && now - requested_at >= max_age_secs` (ANC-6.2); reason is `last_error` |

The worker finds the heights to fetch with `ots::verify` over `a.root`, keeping `Bitcoin` leaves, then passes the fetched headers in. The Domain repeats the verification, so it never trusts the worker's pre-check. `domain/time.rs` parses `YYYY-MM-DDTHH:MM:SSZ` to epoch seconds and rejects any other form.

`domain/receipts.rs` encodes receipts into the one `receipts bytea` column: big-endian `u32` count, then per receipt a length-prefixed URL and length-prefixed bytes. Decoding rejects truncation and trailing bytes. It is pure, so its round trip needs no database.

### kyrbeis-anchoring app

```rust
pub struct DigestWork { pub outbox_id: i64, pub ledger: LedgerId, pub digest_id: DigestId, pub digest: Digest }
pub trait AnchorOutbox  { async fn poll(&self, limit: u32) -> Result<Vec<DigestWork>, AppError>;
                          async fn ack(&self, outbox_id: i64) -> Result<(), AppError>; }
pub trait AnchorStore   { async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AppError>;
    async fn save(&self, a: &Anchor, expected_version: Option<u64>) -> Result<(), AppError>;
    async fn list_pending(&self, limit: u32) -> Result<Vec<Anchor>, AppError>;
    async fn last_submitted_at(&self, ledger: &LedgerId) -> Result<Option<u64>, AppError>; }
pub trait BitcoinHeaders { async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AppError>; }
// Calendar: kyrbeis_ots::Calendar.  Clock: kyrbeis_ledger::Clock.
```

`DigestWork` reuses `Digest`, `DigestId`, `LedgerId`, `AppError` from `kyrbeis-ledger`. `outbox_id` is `i64`, like `OutboxEvent::id`. `save(a, None)` inserts and requires `a.version == 0`; `save(a, Some(v))` updates only a row whose stored version is `v`. A mismatch or an existing row returns `AppError::Journal(JournalError::VersionConflict)` and stores nothing (ANC-12.3). `header` returns `Ok(None)` when the source has no block at that height; an `Err` covers source failure or, later, disagreement between sources. Both keep the anchor Pending.

**Worker.** `AnchorWorker<S, O, C, H, K>` holds the ports, a `WorkerConfig { budget, poll_limit }` and the constant `SUBMISSION_GAP_SECS = 3600`. `tick() -> Result<TickReport, AppError>`; `TickReport { events: Vec<AnchorEvent>, errors: Vec<String> }`. Per-anchor failures go into `errors`; only a failed `poll`, `list_pending` or non-conflict `save` aborts the tick.

1. **Intake** (ANC-11.1, 11.2): poll; for each work, `get(digest_id)`. Missing: `request`, `save(None)`. Present and not `Requested`: `ack`. Present and `Requested`: keep.
2. **Submit** (ANC-7): group `Requested` anchors by ledger, oldest outbox id first. Allowed when `last_submitted_at` is absent or at least the gap old. One per ledger per tick: `calendar.submit`, `record_submission`, `save(Some(v))`, then `ack` the work's outbox id. A failure calls `record_attempt_failure`, saves, and leaves the event unacknowledged.
3. **Upgrade** (ANC-5): for each pending anchor, `calendar.upgrade` per receipt. The first `Some(bytes)` is parsed, headers are fetched, and `upgrade` runs. A refusal counts as an attempt failure.
4. **Fail** (ANC-6.3): after any attempt failure, try `mark_failed`; a budget rejection is the normal "not yet" answer, not an error. A saved `Failed` anchor has its event acknowledged.
5. A `JournalError::VersionConflict` from `save` skips the anchor this tick, leaving its event unacknowledged (ANC-11.4). Nothing is reloaded: the next tick reads every anchor fresh.

**Memory adapters** (ANC-12.2): `MemoryAnchorStore`, `MemoryAnchorOutbox` (`push(ledger, digest_id, digest)` assigns increasing ids; ack marks), `MemoryHeaders` (`set(height, header)`), `MemoryCalendar` (built from receipt bytes and upgrade bytes given by the test, with a `fail_next` switch), `ManualClock` (`set`, `advance`, implements the ledger `Clock`). The Fixtures reach the fake calendar through the test, by `include_bytes!` on `../kyrbeis-ots/tests/fixtures/...`; `src` holds no fixture bytes.

### kyrbeis-pg additions (ANC-13, ANC-14)

`migrations/0002_anchors.sql` creates `anchors` with the columns of ANC-13.1 plus `ledger_id text not null references ledgers`, `version bigint`, `submitted_at bigint`, `requested_at bigint`, `last_error text`, `failure_reason text`. `state` is checked against four lowercase names. One `BEFORE UPDATE OR DELETE` trigger function raises when `OLD.state = 'confirmed'` or when `NEW.root` differs from `OLD.root`. Truncate is not guarded (not required).

`anchors.rs` holds `PgAnchorStore { pool }`, using `store_err` and the `rows` conversions. Insert uses `ON CONFLICT DO NOTHING`, update uses `WHERE digest_id = $1 AND version = $2`, and zero rows affected returns the conflict.

`anchor_outbox.rs` holds `PgAnchorOutbox { pool, outbox: PgOutbox }`. `poll` runs one query joining `outbox o` to `digests d` on `d.ledger_id = o.ledger_id AND d.tree_size = (o.payload->>'tree_size')::bigint`, filtered to `kind = 'DigestCreated' AND acked_at IS NULL`, ordered by `o.id`. The root comes from the `digests` row. `ack` calls `PgOutbox::ack`, so no SQL is duplicated. Existing pg files change only in `lib.rs` (two `mod` lines, two `pub use` lines, doc lines for ANC-13.4 and ANC-17).

## File layout (each at most 280 lines)

```
kyrbeis-ots/      Cargo.toml  src/{lib,error,varint,limits,proof,parse,serialize,verify,calendar}.rs
                  src/client.rs (feature http)   tests/fixtures/{pending.ots,confirmed.ots,README.md}
kyrbeis-anchoring/ Cargo.toml  src/lib.rs
                  src/domain/{mod,anchor,state,events,error,request,submission,upgrade,failure,receipts,time}.rs
                  src/app/{mod,ports,worker,intake,submit,upgrade,report,config}.rs
                  src/app/memory/{mod,store,outbox,headers,calendar,clock}.rs
kyrbeis-pg/       migrations/0002_anchors.sql  src/anchors.rs  src/anchor_outbox.rs  (+ lib.rs lines)
```
Tests sit in each crate's `tests/`, with `common/mod.rs` and `regressions/`.

## Data Models

`anchors` row to `Anchor`: `Pending` reads `receipts`; `Confirmed` reads `bitcoin_height`, `bitcoin_block_hash`, `proof`; `Failed` reads `failure_reason`. A row whose columns do not fit its state is `AppError::Store("bad stored row")`. `u64` fields use the existing checked `bigint` conversions.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Reflection: ANC-2.5, 2.6, 4.1 fold into P5 and P6; ANC-5.4, 5.5 into P7; ANC-12.3, 14.2 share P11. The rest is example or integration tests.

### Property 1: The parser never panics

For any byte string, `parse` returns `Ok` or a typed error.

**Validates: Requirements ANC-8.5**

### Property 2: Proof round trip

For any generated proof, `parse(serialize(p)) == p`.

**Validates: Requirements ANC-8.6**

### Property 3: Verification follows the operations

For any generated proof, `verify(p, p.digest)` returns every attestation with the message an independent fold of the operations produces, and for any `root != p.digest` it returns an error.

**Validates: Requirements ANC-9.1, ANC-9.2**

### Property 4: Root binding

For any anchor and any sequence of commands, including commands carrying another root, the anchor's `root` never changes, and every command carrying another root is rejected.

**Validates: Requirements ANC-3.1, ANC-3.2**

### Property 5: A rejected command changes nothing

For any anchor and any command that returns an error, the anchor value equals its value before the call; a `record_submission` with no receipts is always such an error.

**Validates: Requirements ANC-2.5, ANC-2.6**

### Property 6: Confirmed is terminal

For any command sequence, once the anchor is `Confirmed`, every later command errors and the final state equals the state at confirmation.

**Validates: Requirements ANC-4.1, ANC-4.2**

### Property 7: Confirmation implies a verified proof

For any command sequence with generated proofs and header sets, an anchor in `Confirmed` holds proof bytes that, parsed and verified from its root, reach a Bitcoin attestation whose message equals the header merkle root for that height, and the stored height and block hash are that attestation's and that header's. For any header set that lacks the height or holds a different root, the anchor stays `Pending`.

**Validates: Requirements ANC-5.1, ANC-5.2, ANC-5.4, ANC-5.5**

### Property 8: Failure needs the whole budget

For any anchor, budget and time, `mark_failed` succeeds if and only if attempts have reached `max_attempts` and age has reached `max_age_secs`.

**Validates: Requirements ANC-6.2**

### Property 9: Submission gap

For any schedule of digests across ledgers and clock advances, each ledger gets at most one submission per `SUBMISSION_GAP_SECS` window, always for its oldest `Requested` anchor.

**Validates: Requirements ANC-7.1, ANC-7.2, ANC-7.3**

### Property 10: Duplicate delivery is idempotent

For any list of digest works in which entries may repeat, running ticks over it yields one anchor per digest id, and a repeated delivery leaves the store unchanged.

**Validates: Requirements ANC-11.2**

### Property 11: Stale versions conflict

For any stored anchor and any expected version other than its current one, `save` returns the conflict and the stored anchor is unchanged. Run on the memory store always and on `PgAnchorStore` when `DATABASE_URL` is set.

**Validates: Requirements ANC-12.3, ANC-14.2**

### Property 12: Storage round trip

For any anchor in any state, saving then reading returns an equal anchor (memory and Postgres), and for any receipt list, `decode(encode(r)) == r`.

**Validates: Requirements ANC-14.3**

## Error Handling

- `OtsError` (parse, limits, root mismatch, calendar, timeout, oversize) and `AnchorError` (invalid state, root mismatch, no receipts, header refused, budget not reached, bad proof) are typed enums with fixed text.
- Store and database failures use `AppError::Store` with fixed short messages, as in the existing stores (ANC-14.4).

## Testing Strategy

PBT applies to the parser, verifier, state machine, worker idempotence and storage round trips. Library: `proptest`, at least 256 cases per property (ANC-16.1). Each property is one test, tagged `// proves ANC-n` and `// Feature: anchoring, Property N: <title>`. Seeds go in each crate's `tests/regressions/`. 

| Test file | Proves |
|---|---|
| `kyrbeis-ots/tests/parse_fixtures.rs`, `verify_fixtures.rs` | ANC-8.1, 8.2, 9.1, 15.1 on the real files |
| `parse_errors.rs` | ANC-8.3, 8.4 (bad header, unknown op, truncation, trailing bytes, each limit) |
| `props_parse.rs`, `props_verify.rs` | P1, P2, P3 |
| `client_stub.rs` | ANC-10.1 to 10.5 against a loopback stub server; also asserts `cargo tree -i openssl` is empty (ANC-1.3) |
| `live_calendar.rs` | `#[ignore]`, ANC-10 against the real pools (ANC-16.6) |
| `anchoring/tests/layering.rs` | ANC-1.1, 1.2, 1.6: `std::fs` scan like the ledger's, plus a check that no listed file passes 280 lines |
| `domain_*.rs` | ANC-2 to ANC-6 by example, ANC-5.2 mismatch and missing header |
| `props_*.rs` | P4 to P8, P12 (receipts) |
| `worker_*.rs` | ANC-11.1, 11.3, 11.4, 16.4 scenarios; P9, P10; wrong header height refused |
| `docs.rs` (both crates) | ANC-17: crate docs hold the required sentences |
| `pg/tests/anchor_triggers.rs` | ANC-13.2, 13.3 |
| `pg/tests/anchor_store.rs`, `props_anchor_roundtrip.rs` | ANC-14.1 to 14.4, P11, P12 |
| `pg/tests/anchor_outbox.rs` | join returns the right ledger and digest id; ack hides the work |

Database tests use the existing `test_pool` helper and print "skipped: DATABASE_URL not set" (ANC-16.5). Document ids in tests are valid UUIDs (ANC-16.7). The review step checks with `git diff --stat` that the protected paths are unchanged.

### Open items for the user

- **Fixtures need network access.** The Implementer has none. A pending and a Bitcoin-confirmed `.ots` file for a known sha256 (the python-opentimestamps `examples/` folder is the likely source; check its licence) must be added by hand with their height and merkle root, and recorded in `tests/fixtures/README.md` (ANC-15).
- Confirm decisions 1 to 4, which depart from the text of ANC-1.1, ANC-1.4, the glossary and ANC-12.1.
