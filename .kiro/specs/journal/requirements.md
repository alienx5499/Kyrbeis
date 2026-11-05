# Requirements Document

## Introduction

This feature adds the journal to the crate `kyrbeis-ledger`. A ledger accepts blocks of document writes, numbers every revision, hashes it into one Merkle tree, and issues digests that proofs check against. Postgres, HTTP and anchoring are out of scope.

The journal helps detect tampering; it does not prevent it. `kyrbeis-hash` and `domain::merkle` are reused unchanged; `skeleton/vectors/vectors.json` and `skeleton/packages` do not change.

## Glossary

- **Journal_Module**: `domain::journal`: `src/domain/journal/` in `kyrbeis-ledger`. Pure code.
- **App_Layer**: `src/app/` in `kyrbeis-ledger`: ports, handlers, Memory_Adapters.
- **Ledger_Tip**: The aggregate `LedgerTip { id, next_seq, next_height, tree, tables, current }`. `current` maps (table, document id) to (version, deleted).
- **Write**: `DocumentWrite { table, document_id, expected_version: Option<Version>, op, meta }`; `op` is `WriteOp::Put { data }` or `Delete`.
- **Committed_Block**: `CommittedBlock { height, first_seq, last_seq, revisions, events }`. Each revision is a `RevisionRecord { seq, table, document_id, version, canonical_bytes, leaf_hash, deleted: bool }`.
- **Digest**: `Digest { tip_seq, tree_size, root, issued_at }`.
- **Journal_Event**: `TableCreated`, `BlockCommitted { height, first_seq, last_seq }`, `RevisionAppended { seq, table, document_id, version, leaf_hash }`, `DigestCreated { digest }`. Outbox events are passed to a port in the call that stores the data they describe.
- **Journal_Error**: `EmptyBlock`, `UnknownTable`, `TableExists`, `InvalidTableName`, `VersionConflict`, `WriteAfterDelete`, `DeleteMissing`, `DuplicateDocumentInBlock`, `EmptyLedger`, `Hash(HashError)`, `Merkle(MerkleError)`.
- **App_Error**: Journal_Error, `UnknownLedger`, `UnknownDigest` or `ProofOutOfRange`.
- **Memory_Adapters**: In-memory ports, each with a `writes` counter.

## Requirements

### JRN-1: Value types

**User Story:** As a developer, I want checked values, so that bad input cannot enter.

#### Acceptance Criteria

1. THE Journal_Module SHALL define `LedgerId`, `RevisionSeq(u64)`, `BlockHeight(u64)`, `Version(u64)`, `TableName`, `DocumentId`, `RevisionMeta { actor, reason: Option<String>, at }`, `WriteOp` and `DocumentWrite`.
2. THE Journal_Module SHALL accept a `TableName` only with 1 to 63 characters in `a-z`, `0-9` or `_`, and otherwise return `InvalidTableName`.
3. IF `validate_document_id` rejects a `DocumentId` string, THEN THE Journal_Module SHALL return its error as `Hash`.
4. THE Journal_Module SHALL contain no IO, async code, clock read or randomness.

### JRN-2: Sequence numbers (L2)

**User Story:** As an auditor, I want gap-free sequence numbers.

#### Acceptance Criteria

1. THE Ledger_Tip SHALL give revisions the seq values 0, 1, 2 and so on in commit order, and `next_seq` SHALL equal the next unused seq.
2. FOR ALL sequences of valid and invalid commits, the committed seqs SHALL be exactly 0 to `next_seq - 1`.

### JRN-3: Block heights (L3)

**User Story:** As an auditor, I want gap-free block heights.

#### Acceptance Criteria

1. THE Ledger_Tip SHALL give blocks the heights 0, 1, 2 and so on, raising `next_height` by exactly 1 per commit.

### JRN-4: Atomic commit (L4)

**User Story:** As a developer, I want all-or-nothing blocks.

#### Acceptance Criteria

1. IF any check on any write of a block fails, THEN THE Ledger_Tip SHALL return the error and remain equal in every field, including every leaf of `tree`, to its state before the call.
2. WHEN every write passes, THE Ledger_Tip SHALL push one leaf per write into `tree`, in write order.

### JRN-5: Revision ownership (L5)

**User Story:** As an auditor, I want each revision tied to one block and document.

#### Acceptance Criteria

1. THE Committed_Block SHALL hold one RevisionRecord per write, in write order, with seqs from `first_seq` to `last_seq`, each in exactly one block and one document, and with `deleted` true exactly when the write is a Delete.

### JRN-6: Document versions (L6)

**User Story:** As a developer, I want optimistic version checks.

#### Acceptance Criteria

1. WHEN a Put or Delete write targets a document with no revision and `expected_version` is `None`, THE Ledger_Tip SHALL give the revision version 0.
2. WHEN a Put or Delete write targets a document whose current version is v and `expected_version` is `Some(v)`, THE Ledger_Tip SHALL give the revision version v + 1.
3. IF a Put or Delete write has any other combination of document state and `expected_version`, THEN THE Ledger_Tip SHALL return `VersionConflict`, except as JRN-7 says.
4. FOR ALL command sequences, the versions of each document SHALL run 0, 1, 2 and so on.

### JRN-7: Delete rules (L7)

**User Story:** As a business owner, I want deletions kept, so that they stay visible.

#### Acceptance Criteria

1. WHEN a Delete write passes every check, including JRN-6, THE Ledger_Tip SHALL append a delete revision with version current + 1 and mark the document deleted.
2. IF a write of either kind targets a document whose current revision is a delete, THEN THE Ledger_Tip SHALL return `WriteAfterDelete`.
3. IF a Delete write targets a document with no revision, THEN THE Ledger_Tip SHALL return `DeleteMissing`.
4. THE Ledger_Tip SHALL apply `WriteAfterDelete` and `DeleteMissing` before `VersionConflict`, and no other error takes precedence over `VersionConflict` for a Delete.

### JRN-8: Digest (L8)

**User Story:** As an auditor, I want a digest of the whole journal, so that proofs have a root to check against.

#### Acceptance Criteria

1. WHEN `issue_digest(at)` is called on a Ledger_Tip with at least one revision, THE Ledger_Tip SHALL return a Digest with `tree_size` equal to `next_seq`, `tip_seq` equal to `next_seq - 1`, `root` equal to `tree.root_at(tree_size)` and `issued_at` equal to `at`.
2. IF the Ledger_Tip has no revision, THEN `issue_digest` SHALL return `EmptyLedger`, and `issue_digest` SHALL never change the Ledger_Tip.
3. IF `root_at` fails, THEN `issue_digest` SHALL return its error as `Merkle`.

### JRN-9: Leaf hashes

**User Story:** As an auditor, I want fixed hashing rules, so that outsiders can recompute leaf hashes.

#### Acceptance Criteria

1. WHEN committing a write, THE Ledger_Tip SHALL build a `PreimageInput` with `v` 1, `ledger` the `LedgerId` string, the revision's seq, block height, table, document id and version, the write's op and meta, and `data` from the Put or `None` for a Delete.
2. THE Ledger_Tip SHALL set `canonical_bytes` to `canonical_preimage` of that input, set `leaf_hash` to `leaf_hash` of those bytes, and push that leaf hash into `tree`. THE `deleted` field SHALL be outside the preimage and the leaf hash.
3. IF `canonical_preimage` fails, THEN THE Ledger_Tip SHALL return its error as `Hash`.

### JRN-10: Block checks

**User Story:** As a developer, I want clear errors for bad blocks.

#### Acceptance Criteria

1. IF a block holds no write, THEN THE Ledger_Tip SHALL return `EmptyBlock`.
2. IF a write names a table not created in the ledger, THEN THE Ledger_Tip SHALL return `UnknownTable`.
3. IF two writes of one block name the same (table, document id), THEN THE Ledger_Tip SHALL return `DuplicateDocumentInBlock`.
4. IF `create_table` names an existing table, THEN THE Ledger_Tip SHALL return `TableExists` and stay unchanged.
5. WHEN several checks fail, THE Ledger_Tip SHALL report the first of `EmptyBlock`, `DuplicateDocumentInBlock`, then per write in order `UnknownTable`, `WriteAfterDelete`, `DeleteMissing`, `VersionConflict`, `Hash`.

### JRN-11: Events

**User Story:** As an adapter author, I want an event per state change.

#### Acceptance Criteria

1. WHEN `create_table` succeeds, THE Ledger_Tip SHALL return one `TableCreated` event.
2. WHEN a block commits, THE Committed_Block SHALL carry one `BlockCommitted` event, then one `RevisionAppended` event per revision in seq order, with fields equal to the block's.
3. WHEN a digest is issued, THE App_Layer SHALL pass exactly one `DigestCreated` event to `DigestStore.save` in the call that saves the Digest.

### JRN-12: Layering

**User Story:** As a maintainer, I want the layers kept apart.

#### Acceptance Criteria

1. THE App_Layer SHALL depend only on Journal_Module, `domain::merkle`, `kyrbeis-hash` and its own ports, and Journal_Module SHALL not import App_Layer.
2. THE crate MAY add `serde_json`, at the version in `Cargo.lock` through `kyrbeis-hash`, as a runtime dependency because `WriteOp::Put` carries a `serde_json::Value`; THE crate SHALL add no other runtime dependency; `tokio` (features `macros`, `rt`) MAY be a dev-dependency only.
3. THE crate SHALL keep every new file at or under 280 lines.

### JRN-13: Ports

**User Story:** As a developer, I want ports as traits.

#### Acceptance Criteria

1. THE App_Layer SHALL define async traits `JournalStore` (`create_ledger`, `load_tip`, `create_table(ledger, table, outbox events)`, `append_block(ledger, block, outbox events)`, `revisions(ledger, seq range)`), `DigestStore` (`save(ledger, digest, outbox events)`, `list`, `get`), `Clock` (an RFC 3339 UTC string) and `IdGenerator`.
2. IF `append_block` receives a block whose `first_seq` is not the store's next seq, THEN THE adapter SHALL return an error and store nothing.

### JRN-14: Commands

**User Story:** As a caller, I want commands that return only an id or error.

#### Acceptance Criteria

1. WHEN `CreateLedger { name }` succeeds, THE App_Layer SHALL store an empty ledger and return its `LedgerId`.
2. WHEN `CreateTable { ledger, name }` succeeds, THE App_Layer SHALL store the table and its `TableCreated` event through `JournalStore.create_table` and return `()`.
3. WHEN `CommitBlock { ledger, writes }` succeeds, THE App_Layer SHALL call `append_block` once with the block and its events and return the `BlockHeight`.
4. WHEN `IssueDigest { ledger }` succeeds, THE App_Layer SHALL take `issued_at` from `Clock`, save the Digest and return its `DigestId` from `IdGenerator`.
5. IF a command fails, THEN THE App_Layer SHALL return an App_Error and write to no port; an unknown ledger gives `UnknownLedger`.

### JRN-15: Document queries

**User Story:** As a caller, I want the current document and its history, so that I can show what happened.

#### Acceptance Criteria

1. WHEN `GetDocument` is called, THE App_Layer SHALL return the latest RevisionRecord, or none if its `deleted` is true or the document is unknown.
2. WHEN `GetHistory` is called, THE App_Layer SHALL return every RevisionRecord of the document in version order.
3. WHEN `GetDigest` is called, THE App_Layer SHALL return the Digest, or `UnknownDigest`.

### JRN-16: Proof queries

**User Story:** As an auditor, I want proofs against a digest, so that I can check offline.

#### Acceptance Criteria

1. WHEN `ProveInclusion { ledger, seq, digest_id }` is called with `seq` below the digest's `tree_size`, THE App_Layer SHALL return an `InclusionProof` at that `tree_size` and the leaf hash of that revision.
2. WHEN `ProveConsistency { ledger, old_digest_id, new_digest_id }` is called with the old `tree_size` at most the new, THE App_Layer SHALL return a `ConsistencyProof` for the two sizes.
3. IF `seq` is at or above the digest's `tree_size`, or the old `tree_size` exceeds the new, THEN THE App_Layer SHALL return `ProofOutOfRange`.
4. THE App_Layer SHALL rebuild the proof tree from stored leaf hashes up to the needed `tree_size` on every proof query, with no cache.

### JRN-17: Memory adapters

**User Story:** As a tester, I want a write counter.

#### Acceptance Criteria

1. THE Memory_Adapters SHALL implement every port, and each of `create_ledger`, `create_table`, `append_block` and `save` SHALL raise `writes` by exactly 1.
2. WHEN a query runs, THE `writes` counters SHALL stay unchanged.

### JRN-18: Test duties

**User Story:** As a maintainer, I want tests for every rule.

#### Acceptance Criteria

1. THE test suite SHALL be written and seen to fail before the code it tests.
2. FOR ALL generated sequences of valid and invalid blocks, JRN-2, JRN-3 and JRN-6 SHALL hold after every step.
3. FOR ALL generated journals, each revision's inclusion proof SHALL pass `verify_inclusion` against every later digest, and every pair of digests SHALL pass `verify_consistency` (proves JRN-16).
4. THE test suite SHALL recompute each expected leaf hash itself (proves JRN-9) and compare a Ledger_Tip before and after each failing commit (proves JRN-4).
5. THE test suite SHALL cover each Journal_Error variant, the order in JRN-10.5, JRN-11.3, JRN-14.5, JRN-15 and JRN-17.2.
6. THE property tests SHALL run 256 or more cases, carry a `// proves JRN-n` comment and keep seeds in `tests/regressions/`.
