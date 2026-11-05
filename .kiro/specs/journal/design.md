# Design Document: Journal

## Overview

This design says how to build JRN-1 to JRN-18 in `skeleton/crates/kyrbeis-ledger`. It does not restate rules; read each rule at its JRN id. The journal helps detect tampering; it does not prevent it.

`kyrbeis-hash` and `domain::merkle` are reused unchanged. Nothing in `kyrbeis-hash`, `skeleton/vectors/vectors.json` or `skeleton/packages` changes.

### Facts read from the code

| Fact | Consequence |
| --- | --- |
| `MerkleTree` derives `Debug, Default, PartialEq, Eq`, **not `Clone`**. It has infallible `push`, `size`, `root_at`, `from_leaves`, both proof generators, no leaf accessor. | The commit cannot stage on a clone. It stages in local vectors and touches the tree last. The "tip unchanged" test compares `tree` with `MerkleTree::from_leaves(model_leaves)` through `Eq`. If `Clone` is ever needed, that is a change to `domain::merkle` and needs its own spec. |
| `MerkleError` (`Copy`) and `HashError` are `Clone, PartialEq, Eq`. | `JournalError` derives `Debug, Clone, PartialEq, Eq`. |
| `PreimageInput.data` is `Option<serde_json::Value>`; `Meta.at` is a `String`. | `WriteOp::Put` carries a `serde_json::Value`; `RevisionMeta.at` is a `String`. |
| `canonical_preimage(&PreimageInput) -> Result<Vec<u8>, HashError>`, `leaf_hash(&[u8]) -> [u8; 32]`, `validate_document_id(&str) -> Result<(), HashError>`. | Used as is. |

### Settled gaps

G1 to G4 are now in the requirements: `serde_json` as a runtime dependency (JRN-12.2), the `Merkle` error (JRN-8.3), `RevisionRecord.deleted` (JRN-15.1) and `JournalStore::create_table` (JRN-13.1, JRN-17.1).

## Architecture

### File layout

Every file is at most 280 lines (JRN-12.3). If `commit.rs` nears it, split out `check.rs`.

```
skeleton/crates/kyrbeis-ledger/src/
  lib.rs                  + pub mod app; re-exports
  domain/mod.rs           + pub mod journal;
  domain/journal/
    mod.rs                declarations, re-exports
    ids.rs                LedgerId, DigestId, RevisionSeq, BlockHeight, Version, TableName, DocumentId
    write.rs              RevisionMeta, WriteOp, DocumentWrite
    record.rs             RevisionRecord, CommittedBlock, Digest, JournalEvent
    error.rs              JournalError
    preimage.rs           build_input
    tip.rs                LedgerTip, new, restore, create_table, issue_digest, getters
    commit.rs             impl LedgerTip { commit_block }
  app/
    mod.rs  error.rs  ports.rs  commands.rs  queries.rs  proofs.rs
    memory/{mod.rs, journal.rs, digests.rs, support.rs}
```

### Dependency direction
Arrows run one way: `ids` → `write` → `record`/`preimage` → `tip` → `commit`; `app/ports` and `domain` → `commands`, `queries`, `proofs`; `memory` → `ports`.

`domain::journal` imports only `kyrbeis_hash`, `serde_json`, `domain::merkle` and `std`. `app` imports `domain::journal`, `domain::merkle`, `kyrbeis_hash` and itself (JRN-12.1). Nothing in `domain` has `async`, a clock, randomness or IO (JRN-1.4). Commands return an id or `()`; queries take `&S` and call only read methods (JRN-14, JRN-15, JRN-16).

## Components and Interfaces

### Domain types

```rust
pub struct LedgerId(String);  pub struct DigestId(String);        // new(String), as_str()
pub struct RevisionSeq(pub u64);  pub struct BlockHeight(pub u64);  pub struct Version(pub u64);
pub struct TableName(String);   // new(&str) -> Result<_, InvalidTableName>   (JRN-1.2)
pub struct DocumentId(String);  // new(&str) -> Result<_, Hash(e)> via validate_document_id (JRN-1.3)
// all derive Debug, Clone, PartialEq, Eq, Ord (keys of BTreeMap/BTreeSet)

pub struct RevisionMeta { pub actor: String, pub reason: Option<String>, pub at: String }
pub enum WriteOp { Put { data: serde_json::Value }, Delete }
pub struct DocumentWrite { pub table: TableName, pub document_id: DocumentId,
    pub expected_version: Option<Version>, pub op: WriteOp, pub meta: RevisionMeta }

pub struct RevisionRecord { pub seq: RevisionSeq, pub table: TableName, pub document_id: DocumentId,
    pub version: Version, pub canonical_bytes: Vec<u8>, pub leaf_hash: Hash, pub deleted: bool /* G3 */ }
pub struct CommittedBlock { pub height: BlockHeight, pub first_seq: RevisionSeq,
    pub last_seq: RevisionSeq, pub revisions: Vec<RevisionRecord>, pub events: Vec<JournalEvent> }
pub struct Digest { pub tip_seq: RevisionSeq, pub tree_size: u64, pub root: Hash, pub issued_at: String }
pub enum JournalEvent { TableCreated { table }, BlockCommitted { height, first_seq, last_seq },
    RevisionAppended { seq, table, document_id, version, leaf_hash }, DigestCreated { digest } }
pub enum JournalError { EmptyBlock, UnknownTable, TableExists, InvalidTableName, VersionConflict,
    WriteAfterDelete, DeleteMissing, DuplicateDocumentInBlock, EmptyLedger,
    Hash(HashError), Merkle(MerkleError) /* G2 */ }
```

`Hash` is `domain::merkle::Hash`. `preimage.rs` maps to `kyrbeis_hash::{Meta, Op}` (JRN-9.1).

### LedgerTip

```rust
#[derive(Debug, PartialEq, Eq)]            // not Clone: MerkleTree is not Clone
pub struct LedgerTip { id: LedgerId, next_seq: u64, next_height: u64, tree: MerkleTree,
    tables: BTreeSet<TableName>, current: BTreeMap<(TableName, DocumentId), (Version, bool)> }
impl LedgerTip {
    pub fn new(id: LedgerId) -> Self;
    /// Pure rebuild: tree from the records' leaf hashes in seq order; `current` from the last
    /// record of each document (using `deleted`).
    pub fn restore(id: LedgerId, tables: BTreeSet<TableName>, revisions: &[RevisionRecord], next_height: u64) -> Self;
    pub fn create_table(&mut self, name: TableName) -> Result<JournalEvent, JournalError>;
    pub fn commit_block(&mut self, writes: &[DocumentWrite]) -> Result<CommittedBlock, JournalError>;
    pub fn issue_digest(&self, at: &str) -> Result<Digest, JournalError>;
    // getters: id, next_seq, next_height, tree, tables, current
}
```

### Commit algorithm (JRN-4, 6, 7, 9, 10)

Steps 1 to 4 read `self` and write only local variables, so any early `return Err` leaves every field of the tip, tree included, as it was. Step 5 cannot fail.

```text
1. writes empty                      -> EmptyBlock
2. a (table, document_id) repeats   -> DuplicateDocumentInBlock
3. seq = next_seq; height = next_height; stage = []
   for each write w, in order (the per-write order of JRN-10.5):
     a. w.table not in tables        -> UnknownTable
     b. state = current.get(key)
        state deleted                -> WriteAfterDelete
        Delete and state is None     -> DeleteMissing
     c. (None, None) -> v0 ; (Some((v, false)), Some(v)) -> v + 1 ; else -> VersionConflict
     d. input = build_input(id, seq, height, version, w)
        bytes = canonical_preimage(&input).map_err(Hash)?; leaf = leaf_hash(&bytes)
        stage.push(RevisionRecord { .., deleted: w.op is Delete }); seq += 1
4. events = [BlockCommitted] ++ one RevisionAppended per staged record
5. for r in &stage { tree.push(r.leaf_hash); current.insert(key, (r.version, r.deleted)) }
   next_seq = seq; next_height = height + 1; return CommittedBlock { .. }
```

Step 3b needs no staged state, because step 2 allows one write per document per block. `seq` and `height` use `saturating_add`.

`create_table` returns `TableExists` or inserts and returns `TableCreated`. `issue_digest` returns `EmptyLedger` when `next_seq == 0`, else builds the Digest of JRN-8.1 with `root_at(next_seq).map_err(Merkle)?`.

### Ports (`app/ports.rs`)

Native `async fn` in traits, no `async-trait` crate; the module allows `async_fn_in_trait` (handlers are generic, no `dyn`).

```rust
pub trait JournalStore {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError>;
    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError>;      // UnknownLedger
    async fn create_table(&self, id: &LedgerId, t: &TableName, ev: &[JournalEvent]) -> Result<(), AppError>; // G4
    async fn append_block(&self, id: &LedgerId, b: &CommittedBlock, ev: &[JournalEvent]) -> Result<(), AppError>;
    async fn revisions(&self, id: &LedgerId, range: Range<u64>) -> Result<Vec<RevisionRecord>, AppError>;
}
pub trait DigestStore {
    async fn save(&self, l: &LedgerId, id: &DigestId, d: &Digest, ev: &[JournalEvent]) -> Result<(), AppError>;
    async fn list(&self, l: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError>;
    async fn get(&self, l: &LedgerId, id: &DigestId) -> Result<Option<Digest>, AppError>;
}
pub trait Clock { fn now(&self) -> String; }                                    // RFC 3339 UTC
pub trait IdGenerator { fn ledger_id(&self) -> LedgerId; fn digest_id(&self) -> DigestId; }
```

`revisions` returns the records with seq in the half-open range, in seq order, clamped to what exists.

### Handlers

```rust
pub enum AppError { Journal(JournalError), UnknownLedger, UnknownDigest, ProofOutOfRange, Store(String) }
pub struct CreateLedger { pub name: String }                       pub struct CreateTable { pub ledger: LedgerId, pub name: String }
pub struct CommitBlock { pub ledger: LedgerId, pub writes: Vec<DocumentWrite> }   pub struct IssueDigest { pub ledger: LedgerId }

pub async fn create_ledger<S: JournalStore, I: IdGenerator>(s: &S, i: &I, c: CreateLedger) -> Result<LedgerId, AppError>;
pub async fn create_table<S: JournalStore>(s: &S, c: CreateTable) -> Result<(), AppError>;
pub async fn commit_block<S: JournalStore>(s: &S, c: CommitBlock) -> Result<BlockHeight, AppError>;
pub async fn issue_digest<S: JournalStore, D: DigestStore, K: Clock, I: IdGenerator>(
    s: &S, d: &D, k: &K, i: &I, c: IssueDigest) -> Result<DigestId, AppError>;
```

Each handler loads the tip (read), runs the pure domain step, then makes at most one port write, so a failure before that write leaves every port untouched (JRN-14.5). `commit_block` passes `&block.events` as the outbox of `append_block`; `issue_digest` takes `at` from `Clock` and saves with `[DigestCreated]` (JRN-11.3, JRN-14.4). The ledger id comes from `IdGenerator`; `Store(String)` carries adapter failures (JRN-13.2).

Queries: `get_document` and `get_history(s, ledger, table, doc)` read `revisions(ledger, 0..u64::MAX)` and keep the matching records, already in version order; `get_document` takes the last one and returns `None` when it is missing or `deleted`. `get_digest(d, ledger, id)` returns `UnknownDigest` for `None`.

### Proof queries (`proofs.rs`, JRN-16)

No struct holds a tree. Each query rebuilds one from stored leaf hashes:

```rust
async fn rebuild_tree<S: JournalStore>(s: &S, l: &LedgerId, size: u64)
    -> Result<(MerkleTree, Vec<RevisionRecord>), AppError> {
    let recs = s.revisions(l, 0..size).await?;
    Ok((MerkleTree::from_leaves(recs.iter().map(|r| r.leaf_hash).collect()), recs))
}
```

`prove_inclusion`: get the digest (`UnknownDigest`); `seq >= tree_size` gives `ProofOutOfRange`; rebuild to `tree_size`; `tree.inclusion_proof(seq, tree_size)`; return it with `recs[seq].leaf_hash` (read with `get`, not indexing). `prove_consistency`: get both digests; old `tree_size` above new gives `ProofOutOfRange`; rebuild to the new size; `tree.consistency_proof(old, new)`. Any `MerkleError` (for example a store that returned too few records) maps to `ProofOutOfRange`.

### Memory adapters (`app/memory`, JRN-17)

Each adapter is `Clone + Default` over `Arc<Mutex<State>>` (std `Mutex`; no `.await` inside a lock). A test clones a handle before giving the adapter to a handler, then reads `writes()` and `events()` from the handle.

```rust
struct LedgerState { tables: BTreeSet<TableName>, revisions: Vec<RevisionRecord>, next_height: u64, events: Vec<JournalEvent> }
struct JournalState { ledgers: BTreeMap<LedgerId, LedgerState>, writes: u64 }
pub struct MemoryJournalStore { inner: Arc<Mutex<JournalState>> }   // writes(), events(&LedgerId)
pub struct MemoryDigestStore  { inner: Arc<Mutex<DigestState>> }    // writes(), events()
pub struct MemoryClock(..);  pub struct MemoryIds(..);              // counter-based, fixed formats
```

`create_ledger`, `create_table`, `append_block` and `save` each check, mutate, push events and add 1 to `writes` under one lock, so a call is all or nothing. `append_block` returns `Store` and stores nothing when `block.first_seq` differs from `revisions.len()` (JRN-13.2). `load_tip`, `revisions`, `get` and `list` never touch `writes` (JRN-17.2); `load_tip` calls `LedgerTip::restore`. A poisoned lock maps to `Store`.

## Data Models

The memory store keeps records in seq order, the table set, `next_height`, digests in issue order, and an event vector (the outbox). `current` and `tree` are derived by `restore`; `next_seq` is `revisions.len()`.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Value validation matches its definition

For any string, `TableName::new` succeeds exactly when it has 1 to 63 characters in `a-z`, `0-9`, `_`, and otherwise returns `InvalidTableName`; `DocumentId::new` returns `Hash(e)` with `e` equal to the error of `validate_document_id`, and succeeds when that returns `Ok`.

**Validates: Requirements JRN-1.2, JRN-1.3**

### Property 2: Counters and versions never skip

For any sequence of valid and invalid commits and table creations, after every step the committed seqs are exactly 0 to `next_seq - 1`, `next_height` equals the number of successful commits, and the versions of each document run 0, 1, 2 and so on.

**Validates: Requirements JRN-2.1, JRN-2.2, JRN-3.1, JRN-6.4**

### Property 3: A failing commit changes nothing

For any tip and any block that fails a check, `commit_block` returns an error, and afterwards `next_seq`, `next_height`, `tables` and `current` equal their earlier values and `tree == MerkleTree::from_leaves(model_leaves)`.

**Validates: Requirements JRN-4.1, JRN-10.4**

### Property 4: The first failing check is the reported one

For any tip and any block with several faults, the error equals the one a test-side model reports by walking JRN-10.5; for any write the delete rules and version rules give the outcomes of JRN-6.3 and JRN-7.2 to JRN-7.4.

**Validates: Requirements JRN-6.3, JRN-7.2, JRN-7.3, JRN-7.4, JRN-10.1, JRN-10.2, JRN-10.3, JRN-10.5**

### Property 5: A passing commit appends exactly its writes

For any tip and any valid block, `commit_block` returns one record per write in write order, with seqs from `first_seq` to `last_seq`, versions per JRN-6.1 and JRN-6.2, `deleted` true exactly for Deletes, events `BlockCommitted` then one `RevisionAppended` per record with equal fields, and the tree grew by those leaf hashes in that order.

**Validates: Requirements JRN-4.2, JRN-5.1, JRN-6.1, JRN-6.2, JRN-7.1, JRN-11.2**

### Property 6: Leaf hashes follow the preimage rules

For any valid block, each record's `canonical_bytes` equal `canonical_preimage` of a `PreimageInput` the test builds itself, and `leaf_hash` equals `kyrbeis_hash::leaf_hash(canonical_bytes)`; for any write with float data, the result is `Hash(FloatNotAllowed)`.

**Validates: Requirements JRN-9.1, JRN-9.2, JRN-9.3**

### Property 7: A digest summarizes the whole journal

For any tip with a revision, `issue_digest(at)` returns the fields of JRN-8.1 and the tip is equal before and after; for an empty tip it returns `EmptyLedger`.

**Validates: Requirements JRN-8.1, JRN-8.2**

### Property 8: Every proof verifies against every later digest

For any journal with digests issued between commits, `prove_inclusion` for each revision below a digest's `tree_size` passes `verify_inclusion` against that `root`, and `prove_consistency` for each pair of digests passes `verify_consistency` against both roots.

**Validates: Requirements JRN-16.1, JRN-16.2, JRN-18.3**

### Property 9: Out-of-range proof requests are refused

For any digest and any `seq >= tree_size`, and for any pair with old `tree_size` above new, the proof queries return `ProofOutOfRange`.

**Validates: Requirements JRN-16.3**

### Property 10: History and current document match the commits

For any journal, `get_history` returns a document's records in version order, equal to the test model's list, and `get_document` returns the last, or `None` when deleted or unknown.

**Validates: Requirements JRN-15.1, JRN-15.2**

### Property 11: Writes are counted exactly

For any mix of commands and queries on memory adapters, each successful command raises the total of the `writes` counters by exactly 1, and each failing command and each query leaves every counter unchanged.

**Validates: Requirements JRN-14.5, JRN-17.1, JRN-17.2**

## Error Handling

Each error variant comes from the step that owns it, as named in JRN-1 to JRN-16. No `unwrap`, `expect`, indexing or unchecked arithmetic in `src`. Poisoned locks and store mismatches map to `Store`. Errors carry no document data.

## Testing Strategy

PBT applies to the domain and to handlers over memory adapters (pure logic with in-memory ports). It does not apply to the layering checks of JRN-12, which are smoke tests. Tests come first (JRN-18.1).

### Layout

```
skeleton/crates/kyrbeis-ledger/tests/
  common/mod.rs         strategies, Model, builders   (#![allow(dead_code)], as in kyrbeis-hash)
  journal_types.rs      P1
  journal_commit.rs     P2, P3, P5
  journal_errors.rs     P4; one example per JournalError variant (JRN-18.5)
  journal_hash.rs       P6, P7; JRN-11.1
  app_commands.rs       P11; examples for JRN-11.3, 13.2, 14.1 to 14.4
  app_queries.rs        P10; JRN-15.3
  app_proofs.rs         P8, P9; JRN-16.4 example
  layering.rs           JRN-12 smoke: scans src imports, Cargo.toml and line counts
  regressions/<file>.txt   one proptest seed file per property file
```

Each test file stays at or under 280 lines.

### Strategies and model

- `arb_table()` draws from three names; `arb_doc()` maps an index 0 to 3 to a lowercase UUID, so documents repeat; `arb_data()` makes JSON with string and integer leaves under 2^53.
- `arb_write(model)` picks Put or Delete and an `expected_version` that is correct, wrong or absent, from the model's state.
- `arb_block(model)` makes 1 to 5 writes with optional injected faults (empty, duplicate, unknown table, deleted target, wrong version, float data).
- `Model` holds leaf hashes, per-document `(version, deleted)`, `next_seq`, `next_height`, `expected_error(block)` and its own preimage builder. It never calls `LedgerTip`.

### Configuration

Every property runs `ProptestConfig { cases: 256, failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/<file>.txt"))), .. }` and carries `// proves JRN-n` (JRN-18.6). A real bug also opens a bugfix spec. Tag format: **Feature: journal, Property N: title**.

Async handlers run in proptest through `tokio::runtime::Builder::new_current_thread().build()` and `block_on`; example tests use `#[tokio::test]`. The only new dev-dependency is `tokio = { version = "1", features = ["macros", "rt"] }` (JRN-12.2).

### Examples and edge cases

- One example per `JournalError` variant, and one per adjacent pair of checks in JRN-10.5.
- `MemoryDigestStore.events()` holds exactly one `DigestCreated` after one `issue_digest` (JRN-11.3).
- A stale `first_seq` errors and leaves `writes` unchanged (JRN-13.2).
- A proof query for an old digest after more commits still verifies (JRN-16.4).
- Failing-commit tests snapshot plain fields by value and compare `tree` through `Eq`; no `Clone` is needed.

Commands: `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`.
