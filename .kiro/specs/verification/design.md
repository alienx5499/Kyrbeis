# Design Document

## Overview

`kyrbeis-verification` recomputes everything from stored bytes and states whether history changed without being detected. It adds no storage code. A run has two steps: the Service reads the ports into one `VerificationInputs` value, then the Domain turns that value into a `Report`. The Domain is a pure function, so the Report is deterministic (V-REP.3) and the property tests can mutate inputs without a database (V-TST.2).

Once an anchor is confirmed, a rewrite of history before its digest is found. A rewrite of the database and the mirror inside the protection window is not found (V-THR row 8). Kyrbeis does not prevent tampering.

Ids (V-ALT, V-GAP, ...) refer to `requirements.md`; their rules are not restated here.

## Architecture

`domain` has no IO and no async; `app` depends on traits only and is a query (V-LAY.3). The composition root is not touched.

### Crate layout (every file at most 280 lines, V-LAY.6)

Domain: `inputs.rs` (`VerificationInputs`, `HeaderOutcome`), `finding.rs`, `report.rs` (Report, ordering, dedupe), `config.rs` (`VerifyConfig`), `window.rs` (age), `revisions.rs` (V-ALT, V-GAP.1/.2), `digests.rs` (V-DIG, V-DMS, V-TIP, V-GAP.4), `anchors.rs` (V-ANC, V-AMS, V3 incompletes), `verify.rs` (the pipeline), plus `mod.rs`.

App: `ports.rs` (read traits), `readonly.rs` (wrappers over the existing ports), `collect.rs` (reads and header outcome mapping), `run.rs` (`verify_ledger` = collect, then `domain::verify`), `error.rs`, `mod.rs`.

Tests live in `tests/` (domain, app, props, pg_ and layering files, plus `support/` and `regressions/`), each file at most 280 lines.

### Cargo

Dependencies: `kyrbeis-hash`, `-ledger`, `-anchoring`, `-ots` (`default-features = false`), `serde_json`. Dev-dependencies: `kyrbeis-pg`, `-mirror`, `-btc-headers` (pure functions and `HeaderError` text only), `sqlx` (tamper SQL only), `proptest`, `tokio`.

`layering.rs` reads `Cargo.toml` and `src/` as text and fails on a `[dependencies]` entry for `kyrbeis-pg` or `kyrbeis-mirror` (V-LAY.5), and on `std::fs`, `std::net`, `async` or `tokio` in `src/domain` (V-LAY.1).

## Components and Interfaces

### Read ports and wrappers (V1)

The existing `JournalStore`, `DigestStore`, `AnchorStore` and `Mirror` traits also carry write methods, so the Service takes narrower traits from `app/ports.rs`:

```rust
pub trait JournalRead { async fn revisions(&self, l: &LedgerId) -> Result<Vec<RevisionRecord>, AppError>; }
pub trait DigestRead  { async fn digests(&self, l: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError>; }
pub trait AnchorRead  { async fn anchor(&self, id: &DigestId) -> Result<Option<Anchor>, AppError>; }
pub trait MirrorRead  { async fn entries(&self, l: &LedgerId) -> Result<Vec<MirrorEntry>, AppError>; }
pub trait HeaderRead  { async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError>; }
```

`app/readonly.rs` has one wrapper per trait (`ReadJournal<'a, S: JournalStore>(&'a S)` and so on) that calls one read method (`revisions(l, 0..u64::MAX)`, `list`, `get`, `entries`, `header`). `Clock` is used as is. No write method is reachable from `run.rs` (V1.1); the counting adapters below show V1.2.

### Service

```rust
pub async fn verify_ledger<J, D, A, M, H, K>(j: &J, d: &D, a: &A, m: &M, h: &H, k: &K,
    ledger: &LedgerId, cfg: &VerifyConfig) -> Result<Report, VerifyError>
```

Read order is mirror, digests, revisions, anchors, headers, clock, so a digest committed during the run is never longer than the revisions read. Any port error other than a header error returns `VerifyError::Port(AppError)` and no Report (V-REP.4).

### Header outcome mapping (V3)

`collect.rs` fetches the header once per distinct `bitcoin_height` of a confirmed anchor and stores a `HeaderOutcome` per height:

| `BitcoinHeaders::header` result | `HeaderOutcome` | `IncompleteReason` if needed |
|---|---|---|
| `Ok(Some(h))` | `Found(h)` | none |
| `Ok(None)` | `NotFound` | `HeaderNotFound` |
| `Err(AppError::Store("header disagreement"))` | `Disagree` | `HeadersDisagree` |
| `Err(AppError::Store(t))`, `t` starts with `"header "` | `Unavailable` | `HeadersUnavailable` |
| any other `Err` | not an outcome: returned as `VerifyError::Port` | none |

The Domain adds an `IncompleteCheck { digest_id, bitcoin_height, reason }` only when it reaches the header step for that anchor, and never adds a Finding for it (V3.4). The strings are constants in `collect.rs`; a test builds them from `HeaderError::text()` so a rename fails a test (Open points).

### Errors

```rust
pub enum VerifyError { Port(AppError), BadClock }   // Display + std::error::Error, fixed texts
```

`BadClock`: `Clock::now()` is not `YYYY-MM-DDTHH:MM:SSZ`, so no age can be judged.

## Data Models

```rust
pub struct VerifyConfig { pub window_secs: u64 }          // Default: 6 * 3600 (V-AMS.4)

pub enum HeaderOutcome { Found(BlockHeader), NotFound, Disagree, Unavailable }

pub struct VerificationInputs {
    pub ledger: LedgerId,
    pub revisions: Vec<RevisionRecord>,                   // port order
    pub digests: Vec<(DigestId, Digest)>,
    pub anchors: BTreeMap<DigestId, Option<Anchor>>,      // stored digest ids and mirror digest ids
    pub mirror: Vec<MirrorEntry>,                         // ascending tree_size
    pub headers: BTreeMap<u64, HeaderOutcome>,
    pub now: String,
}

pub enum TamperFinding {           RevisionAltered { seq, table, document_id, version, expected_leaf: Hash, actual_leaf: Hash },
    RevisionMissing { seq }, RevisionInjected { seq },
    DigestMismatch { digest_id, expected_root: Hash, actual_root: Hash },
    DigestMissing { tree_size }, TipRegressed { mirrored_size, stored_size },
    AnchorMismatch { digest_id, bitcoin_height: u64 }, AnchorMissing { digest_id },
}
pub enum IncompleteReason { HeadersDisagree, HeadersUnavailable, HeaderNotFound }
pub struct IncompleteCheck { pub digest_id: DigestId, pub bitcoin_height: u64, pub reason: IncompleteReason }

pub struct Report { pub findings: Vec<TamperFinding>, pub incomplete: Vec<IncompleteCheck>, pub truncated: bool }
impl Report { pub fn clean(&self) -> bool { self.findings.is_empty() }       // V-REP.1 by construction
              pub fn complete(&self) -> bool { self.incomplete.is_empty() && !self.truncated } }
```

`clean` and `complete` are methods, so a Report cannot contradict its lists. All types derive `Debug, Clone, PartialEq, Eq`.

### Pipeline and finding order

`verify()` runs these steps; each step only appends findings.

1. **Revisions** (`revisions.rs`). For each row: `expected_leaf = leaf_hash(canonical_bytes)`; decode the bytes with `serde_json`; compare `seq`, `table`, `document_id`, `version` with the row's columns. Any difference, an undecodable body, or `expected_leaf != leaf_hash` gives `RevisionAltered` (V-ALT.1, V-ALT.2, V2). Gaps and extras follow.
2. **Digest roots** (`digests.rs`). Build a tree from the recomputed leaves of the first row at each seq. For each stored digest ascending by `tree_size`: if seqs `0..tree_size` are not all present, `DigestMismatch` (V-DIG.3; both roots are the stored root, see Open points); otherwise rebuild the root and compare (V-DIG.1/.2). Then for each adjacent pair whose prefixes are complete, build `consistency_proof(a, b)` from the recomputed tree and call `verify_consistency(stored_a, stored_b, proof)`; a failure adds `DigestMismatch` for the later digest unless it already has one (V-DIG.4).
3. **Mirror** (`digests.rs`). For each Mirror_Entry: no stored digest with that `tree_size` gives `DigestMissing`; same size and different root gives `DigestMismatch` with `actual_root` from the mirror and `expected_root` the rebuilt root (V-DMS). `stored_size = revisions.len()`; `TipRegressed` if it is below the largest mirrored `tree_size` (V-TIP).
4. **Anchors** (`anchors.rs`), described below.
5. **Sort and dedupe** (`report.rs`).

Order (V-REP.2): sort by the tuple `(seq, tree_size, digest_id, kind)`, with a missing component last and `kind` the enum declaration order. Digest findings get `tree_size` from the digest id through a map built from the stored digests (`DigestMissing` and `TipRegressed` use their own size fields). Duplicates are removed.

## Localising missing, injected and cut-off revisions (settles V-GAP)

Revision-level findings come from the rows alone; digests then confirm or widen them.

- **Claimed seq.** A row claims the `seq` in its canonical bytes when they decode, else its column `seq`.
- **Missing.** Let `max` be the highest column seq. Each seq in `0..=max` that no row has as column seq gives `RevisionMissing { seq }` (V-GAP.1).
- **Injected.** When more than one row claims the same seq, every row except the first by column seq gives `RevisionInjected { seq: claimed }` (V-GAP.2). The finding names the contested seq, not the row that was added. This covers a Postgres insert in the middle: `UNIQUE (ledger_id, seq)` forces the Tamperer to renumber later rows, and the inserted row and the row it displaced claim the same seq. Renumbered rows also give `RevisionAltered`.
- **Cut tail.** No row-level finding. It appears as `DigestMismatch` for every stored digest with `tree_size > stored_size` (V-DIG.3), and as `TipRegressed` when a mirror entry covers the cut part (V-TIP).
- **Consistency break (V-GAP.4).** Let `j` be the highest matching digest (rebuilt equals stored) below the first mismatching digest `i`. If no `RevisionAltered`, `RevisionMissing` or `RevisionInjected` has a seq in `[size_j, size_i)`, add one `RevisionInjected { seq: size_j }`. It names the lowest seq that digest `i` alone covers. With no matching digest below `i` nothing is added, because there is no consistency to break. Rows beyond the newest digest and mirror entry add no finding (V-GAP.3).

## Anchors (V-ANC, V-AMS)

For each stored digest with a `Confirmed { bitcoin_height, proof_bytes, .. }` anchor, in order, stopping at the first failing step with one `AnchorMismatch { digest_id, bitcoin_height }`:

1. `anchor.root != digest.root` (V-ANC.3).
2. `kyrbeis_ots::parse::parse(proof_bytes)` fails (V-ANC.2).
3. `kyrbeis_ots::verify::verify(&proof, &digest.root)` fails (`RootMismatch`) or returns no `Attestation::Bitcoin { height }` with `height == bitcoin_height`.
4. Look up `headers[bitcoin_height]`: `Found(h)` passes when some such attestation has `message == h.merkle_root` (raw header byte order, as `BlockHeader` documents); otherwise `AnchorMismatch`. `NotFound`, `Disagree`, `Unavailable` give an `IncompleteCheck` (V3).

The proof runs from the stored digest root, never from `anchor.root` (V2.2). Anchors in other states skip the proof check (V-ANC.4).

`AnchorMissing { digest_id }` when a stored digest has no `Confirmed` anchor and is older than the Window (V-AMS.1), or when a Mirror_Entry has `ots: Some(_)` and `anchors[digest_id]` is `None` (V-AMS.2). A younger digest adds nothing (V-AMS.3).

### Age against the Window (`window.rs`)

`kyrbeis_anchoring::domain::time::parse_utc` converts the `String` timestamps to seconds. `age = now_secs.saturating_sub(issued_secs)`; a digest is old when `age > window_secs`. `issued_at` is not covered by the digest root, so the Tamperer could write a future time to escape `AnchorMissing`. The Domain uses the earlier of the stored `issued_at` and the mirror's `issued_at` for the same `tree_size`, and treats an unparseable `issued_at` as old. An unparseable `now` is `VerifyError::BadClock`.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: A ledger built through the real handlers is clean

For any sequence of blocks (1 to 12 blocks of 1 to 4 writes over two tables and four documents, puts and deletes) committed with `commit_block`, with any set of `issue_digest` calls between blocks and the mirror published for each digest, `verify` returns no findings and no incomplete checks.

**Validates: Requirements V-REP.1, V-TST.2**

### Property 2: Any single byte flip is found

For any such ledger and any one stored revision, flipping any one byte of its `canonical_bytes` or of its `leaf_hash` (digested or not) yields at least one finding, including `RevisionAltered` for that seq.

**Validates: Requirements V2.1, V-ALT.1, V-TST.2**

### Property 3: The Report is deterministic

For any `VerificationInputs`, including mutated ones, `verify` run twice returns equal Reports, and `findings` is sorted by the V-REP.2 key without duplicates.

**Validates: Requirements V-REP.2, V-REP.3, V-TST.2**

## Error Handling

- Port error other than a header error: `VerifyError::Port`, no Report (V-REP.4).
- Header disagreement, source failure or not found: `IncompleteCheck`, `complete()` false, no Finding (V3). Callers never print "clean" when `complete()` is false (V3.3).
- Runaway gaps: a Tamperer can store `seq = 10^12`. Gap enumeration stops after 10 000 `RevisionMissing` findings and sets `truncated`, so `complete()` is false. No allocation depends on a seq value.

## Testing Strategy

**Domain tests** (`domain_*.rs`): hand-built inputs, one test per finding kind and boundary (age equal to the Window, tail with and without a mirror entry, each header outcome, unparseable proof). One real-chain test runs the unchanged `confirmed.ots` with its own stamped digest against `block-358391.hex` through `kyrbeis_btc_headers::header::merkle_root` and passes; with the digest changed it gives `AnchorMismatch`.

**Property tests** (`props_*.rs`): the three properties above, `ProptestConfig { cases: 256, failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/<file stem>.txt"))) }`, each tagged `// proves V-REP`, `// proves V2`, `// proves V-REP`. Strategies (`support/strategies.rs`) follow the shape of `kyrbeis-pg` `arb_write`. `support/build.rs` drives `commit_block`, `issue_digest` and `MemoryMirror` over the memory stores, then calls the collect step so mutation tests act on a `VerificationInputs` value.

**Service tests** (`app_*.rs`) with memory adapters for every port: the existing memory stores, `MemoryHeaders`, `MemoryMirror` and a test `FixedClock`. `support/counting.rs` wraps those stores in full trait impls that count write calls and read calls. V1: after a run, writes are 0 and reads are above 0 (V1.2). V3: `support/headers.rs` `ScriptedHeaders` returns `Ok(None)`, `Err(Store(HeaderError::Disagreement.text()))`, `Err(Store(HeaderError::SourceFailed.text()))` or `Err(Store("db down"))`, and the test checks the mapping table, `complete() == false`, and that no Finding appears.

**Postgres tamper tests** (`pg_*.rs`, V-THR, V-TST.4 to .6). Each starts with `let Some(pool) = test_pool().await else { return };`, a copy in `support/pg.rs` of the `kyrbeis-pg/tests/common` helper: it prints "skipped: DATABASE_URL not set" and returns when the variable is unset. Each test uses a `fresh_ledger()` id and a UUID-shaped `IdGenerator`. Tests are nextest-safe: each builds its own fresh ledger id and shares no in-process state.

Test flow:

1. Build through `PgJournalStore`, `PgDigestStore` and the real handlers; publish `MemoryMirror` entries; save anchors with `PgAnchorStore::save(&Anchor, None)` (version 0).
2. Fixtures are read by path from `CARGO_MANIFEST_DIR/../kyrbeis-ots/tests/fixtures/confirmed.ots` and `../kyrbeis-btc-headers/tests/fixtures/block-358391.hex`. `support/fixtures.rs::anchor_for(root)` parses `confirmed.ots`, sets `proof.digest = root`, serializes, and runs `verify` to get the Bitcoin message at height 358391. `MemoryHeaders` holds that message as the `merkle_root` of block 358391 (see Open points).
3. `support/tamper.rs::tamper(&pool, |tx| sql)` opens one transaction and runs, in order: `SET LOCAL lock_timeout = '10s'`, `SELECT pg_advisory_xact_lock(TAMPER_LOCK_KEY)` (one fixed `i64` constant in this file), `SET LOCAL session_replication_role = replica`, the attack SQL, then commit.
4. Run `verify_ledger`, keep the Report, then call `purge(&pool, &ledger)` (the same helper and the same key, so it also runs inside the lock; it bypasses triggers and deletes from every table with a `ledger_id` column, children first), then assert. The purge precedes the assertions, so a failing test leaves no tampered row behind.

**Threat table** (V-THR). `k` is the tampered seq, `m` the new length, `D(n)` the stored digests with `tree_size > n`.

| Test (named after the attack) | Tamper SQL | Expected findings (exact set) |
|---|---|---|
| `edit_one_revision_data` | forge `canonical_bytes` of seq `k`, keep `leaf_hash` | `RevisionAltered{k}` with the recomputed and stored leaves; `DigestMismatch` for each digest in `D(k)` |
| `delete_revision_in_middle` | `DELETE` seq `k` | `RevisionMissing{k}`; `DigestMismatch` for each digest in `D(k)` |
| `insert_revision_in_middle` | renumber rows `>= k` upward (descending), insert forged row at `k` with a correct leaf | `RevisionInjected{k}`; `RevisionAltered` for each renumbered row; `DigestMismatch` for each digest in `D(k)` |
| `cut_newest_revisions_off_tail` | `DELETE` seq `>= m` | `TipRegressed{mirrored_size, m}` when a mirrored digest covers the cut part; `DigestMismatch` for each digest in `D(m)` |
| `delete_anchor_rows` | `DELETE FROM anchors` for the ledger | `AnchorMissing` for each digest older than the Window |
| `delete_digest_rows` | `DELETE` anchors, then digests, of the ledger | `DigestMissing{tree_size}` for each deleted digest; the mirror entries carry no `.ots` |
| `rewrite_journal_and_recompute_digests` | forge all bytes and leaves, new digest rows, anchors kept; mirror empty | `AnchorMismatch{digest_id, 358391}` for each digest anchored before the rewrite and none for the later unanchored digest. With the mirror filled: also `DigestMismatch` per mirrored digest (V-DMS.2) |
| `rewrite_database_and_mirror_inside_window` | as above, mirror rewritten too, digests younger than the Window with no confirmed anchor | clean and complete; the comment names the residual risk: a rewrite before an anchor is confirmed is not detected |
| `no_tampering` | none | clean and complete, with confirmed anchors and a mirror |

## Open points

Where the code differs from the assumptions in `requirements.md`. Requirements are unchanged.

1. **Workspace member line.** Root `Cargo.toml` has `members = ["skeleton/crates/*"]`, so a new crate directory needs no edit (V-LAY.4). `Cargo.lock` still changes.
2. **Fixture root.** `confirmed.ots` stamps a file hash, not a ledger root, so V-ANC.3 and step 3 can never pass against the real header for a real digest. Postgres tests re-root the proof; only the domain test proves the real fixture against the real header.
3. **Header errors are text.** `BitcoinHeaders::header` returns `AppError`, and `HeaderError` maps to `AppError::Store(fixed text)` (`kyrbeis-btc-headers/src/error.rs`). Disagreement and source failure are told apart by that text. A typed variant would be safer but changes an existing crate.
4. **Unique key.** Postgres cannot hold two rows with one column seq, so the claimed-seq rule handles real injections.
5. **V-GAP.4 label.** A forged edit with a recomputed leaf lands in `RevisionInjected{size_j}` plus `DigestMismatch`. The evidence says only "changed after seq `size_j`".
6. **`bitcoin_height` for non-confirmed anchors.** `AnchorMismatch` has a plain `u64`, so V-ANC.3 is applied to confirmed anchors only.
7. **V-DIG.3 root values.** When fewer than `tree_size` revisions exist no root can be rebuilt; `expected_root` is the stored root as well.
8. **Canonical bytes also hold `ledger` and `op`.** V-ALT.2 lists four fields; checking the other two is cheap and not designed here.
9. **Report shape.** `truncated` (gap cap) and the methods `clean()`/`complete()` go beyond the glossary shape.
10. **Locking.** Triggers are bypassed with `SET LOCAL session_replication_role = replica` (superuser only, this transaction only), which takes no table lock; `ALTER TABLE ... DISABLE TRIGGER` deadlocked with tests in other processes. Nextest runs each test in its own process, so tamper transactions are serialised with an advisory transaction lock; `lock_timeout = '10s'` bounds that wait.
