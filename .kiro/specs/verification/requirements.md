# Requirements Document

## Introduction

Verification is the promise of Kyrbeis. Given only what is stored (journal, digests, anchors), the public mirror and Bitcoin headers, one run states whether anyone changed history without being detected, and if so what changed and where. The run must catch a Postgres superuser who disabled the triggers and edited rows. Once an anchor is confirmed, history up to its digest cannot be rewritten without a finding. Kyrbeis detects tampering; it does not prevent it, and it cannot detect a rewrite of the database and the mirror made inside the protection window.

The feature adds one crate with a pure domain and a thin app service over existing ports. It adds no storage code. 

## Glossary

- **Verification_Crate**: `skeleton/crates/kyrbeis-verification`. **Domain**: its `src/domain`, pure code. **Service**: its `src/app`, which uses ports only.
- **Existing_Crates**: `kyrbeis-hash`, `kyrbeis-ledger`, `kyrbeis-ots`, `kyrbeis-anchoring`, `kyrbeis-pg`, `kyrbeis-btc-headers`, `kyrbeis-mirror`.
- **Ports used**: `JournalStore::revisions`, `DigestStore::list`, `AnchorStore::get`, `Mirror::entries` (ascending `tree_size`), `BitcoinHeaders::header` and `Clock::now`.
- **Verification_Inputs**: the ledger's revisions in seq order, its digests with their ids, the anchor of each digest id or none, the Mirror_Entries, the headers needed by confirmed anchors, and `now`.
- **Mirror_Entry**: `{ ledger, digest_id, tree_size, root, issued_at, ots }` as defined by headers-and-mirror.
- **Report**: `{ clean, findings, incomplete }`. **Finding**: a Tamper finding. **Incomplete_Check**: an anchor whose header could not be settled (V3).
- **Window**: the protection window, default 6 hours, set through `VerifyConfig`.
- **Tamperer**: a Postgres superuser who bypasses the triggers (`SET session_replication_role = replica`, or `ALTER TABLE ... DISABLE TRIGGER USER`), edits rows, then `ENABLE TRIGGER USER`, in one transaction.
- **Fixtures**: `kyrbeis-ots` `tests/fixtures/confirmed.ots` and `kyrbeis-btc-headers` `tests/fixtures/block-358391.hex`.

## Requirements

### V-ALT: Altered revision

**User Story:** As an auditor, I want an edited revision named exactly, so that I know which row no longer matches its own bytes.

#### Acceptance Criteria

1. IF the stored `leaf_hash` of a revision differs from `leaf_hash(canonical_bytes)`, THEN THE Domain SHALL report `RevisionAltered { seq, table, document_id, version, expected_leaf, actual_leaf }` with `expected_leaf` recomputed from the bytes and `actual_leaf` as stored.
2. IF the `seq`, `table`, `document_id` or `version` in the canonical bytes (or the bytes themselves) differ from the row's own column, THEN THE Domain SHALL report `RevisionAltered`.

### V-GAP: Missing and injected revisions

**User Story:** As an auditor, I want deleted and inserted rows reported by seq, so that a changed journal length is not hidden.

#### Acceptance Criteria

1. IF a seq between 0 and the highest stored seq has no revision, THEN THE Domain SHALL report `RevisionMissing { seq }` for each such seq.
2. IF a seq appears on more than one revision, THEN THE Domain SHALL report `RevisionInjected { seq }` once for each extra row.
3. IF the stored journal is longer than the tree size that the newest digest and the newest Mirror_Entry allow, and every digest root still matches the revisions it covers, THEN THE Domain SHALL accept the extra newer revisions as not yet digested.
4. IF a revision lies inside the prefix covered by a digest and breaks that digest's consistency with the next digest, THEN THE Domain SHALL report `RevisionInjected` for the lowest such seq.

### V-DIG: Digest mismatch and consistency

**User Story:** As an auditor, I want every stored digest recomputed, so that a changed prefix is caught.

#### Acceptance Criteria

1. THE Domain SHALL rebuild each digest's root from the leaves recomputed under V2 at that digest's `tree_size`.
2. IF the rebuilt root differs from the stored root, THEN THE Domain SHALL report `DigestMismatch { digest_id, expected_root, actual_root }` with `expected_root` rebuilt and `actual_root` stored.
3. IF fewer than `tree_size` revisions are stored for a digest, THEN THE Domain SHALL report `DigestMismatch` for that digest.
4. THE Domain SHALL check that each digest is consistent with the next digest by `tree_size`, and SHALL report `DigestMismatch` for the later digest when it is not.

### V-ANC: Anchor mismatch

**User Story:** As an auditor, I want confirmed anchors checked against Bitcoin, so that a rewritten journal cannot reuse them.

#### Acceptance Criteria

1. WHEN an anchor is `Confirmed`, THE Domain SHALL parse its `proof_bytes`, run the proof from the stored digest root, and compare the Bitcoin attestation message with the `merkle_root` of the header at the anchor's height.
2. IF the proof does not reach that `merkle_root`, or the proof cannot be parsed, THEN THE Domain SHALL report `AnchorMismatch { digest_id, bitcoin_height }`.
3. IF the anchor's own `root` differs from its digest's stored root, THEN THE Domain SHALL report `AnchorMismatch { digest_id, bitcoin_height }`.
4. WHEN an anchor is not `Confirmed`, THE Domain SHALL skip the proof check and leave the anchor to V-AMS.

### V-AMS: Anchor missing

**User Story:** As an auditor, I want a digest that should be anchored but is not to be reported, so that deleting anchor rows does not silence the check.

#### Acceptance Criteria

1. IF a digest is older than the Window and has no `Confirmed` anchor, THEN THE Domain SHALL report `AnchorMissing { digest_id }`.
2. IF a Mirror_Entry holds an `.ots` proof for a digest id whose anchor row is gone, THEN THE Domain SHALL report `AnchorMissing { digest_id }`.
3. WHEN a digest is younger than the Window and has no confirmed anchor, THE Domain SHALL add no finding for it.
4. THE Service SHALL read the Window from `VerifyConfig`, with a default of 6 hours.

### V-DMS: Digest missing

**User Story:** As an auditor, I want a digest known to the mirror but gone from the database to be reported, so that deleting digest rows is detected.

#### Acceptance Criteria

1. IF a Mirror_Entry has no stored digest with the same `tree_size`, THEN THE Domain SHALL report `DigestMissing { tree_size }`.
2. IF a Mirror_Entry has a stored digest with the same `tree_size` and a different root, THEN THE Domain SHALL report `DigestMismatch` for that digest, with `actual_root` taken from the mirror.

### V-TIP: Tip regressed

**User Story:** As an auditor, I want a shortened journal reported, so that a cut tail is detected.

#### Acceptance Criteria

1. IF the number of stored revisions is lower than the largest `tree_size` among the Mirror_Entries, THEN THE Domain SHALL report `TipRegressed { mirrored_size, stored_size }`.

### V1: Read only

**User Story:** As an operator, I want verification to be safe to run anywhere, so that it never changes the evidence.

#### Acceptance Criteria

1. THE Service SHALL receive only read ports and SHALL call no method that writes.
2. WHEN a run completes, THE test SHALL show that the count of write-capable calls is zero.

### V2: Recompute everything

**User Story:** As an auditor, I want no stored hash trusted, so that a Tamperer who recomputes stored hashes still fails.

#### Acceptance Criteria

1. THE Domain SHALL recompute every leaf from `canonical_bytes`, every root from those leaves, and every anchor result from its proof and the header.
2. THE Domain SHALL use the stored `leaf_hash` and stored roots only as the values to compare against.

### V3: Header outcomes

**User Story:** As an auditor, I want an unsettled header reported on its own, so that a network problem is never read as clean or as tampering.

#### Acceptance Criteria

1. IF `BitcoinHeaders::header` reports disagreement between its sources or a source error for a confirmed anchor, THEN THE Service SHALL add an Incomplete_Check naming the digest id, the height and the reason `HeadersDisagree` or `HeadersUnavailable`.
2. IF the header at the anchor's height does not exist, THEN THE Service SHALL add an Incomplete_Check with the reason `HeaderNotFound`.
3. WHILE an Incomplete_Check exists, THE Report SHALL show `complete` as false, and no caller SHALL describe the run as verified clean.
4. THE Service SHALL add no Finding for an anchor because of an Incomplete_Check.

### V-REP: Report shape and order

**User Story:** As an auditor, I want one stable report, so that two runs on the same data are comparable.

#### Acceptance Criteria

1. THE Report SHALL set `clean` to true exactly when `findings` is empty.
2. THE Report SHALL order findings by seq, then `tree_size`, then digest id, and then by finding kind.
3. WHEN the same Verification_Inputs are supplied twice, THE Domain SHALL produce equal Reports.
4. IF a port returns an error other than a header error, THEN THE Service SHALL return that error and no Report.

### V-THR: Threat table tests

**User Story:** As a maintainer, I want one test per attack, so that each promise is proven.

#### Acceptance Criteria

1. THE Verification_Crate SHALL have one test per row below, named after the attack, each run as a Tamperer with triggers disabled in one transaction.
2. WHEN no tampering is done, THE test SHALL assert a clean and complete Report.

| Attack | Expected result |
|---|---|
| Edit one revision's data | `RevisionAltered`, and `DigestMismatch` for every digest covering it |
| Delete a revision in the middle | `RevisionMissing` and `DigestMismatch` |
| Insert a revision in the middle | `RevisionInjected` and `DigestMismatch` |
| Cut the newest revisions off the tail | `TipRegressed`, once a digest covering them is mirrored |
| Delete anchor rows | `AnchorMissing` |
| Delete digest rows | `DigestMissing` |
| Rewrite the whole journal and recompute every digest | `AnchorMismatch`, only for digests confirmed before the rewrite |
| Rewrite database and mirror inside the protection window | not detected: the test asserts clean, and its comment names the residual risk |
| No tampering | clean |

### V-TST: Test strategy

**User Story:** As a maintainer, I want tests written first and honest, so that a passing run means something.

#### Acceptance Criteria

1. THE Verification_Crate SHALL have pure Domain tests for every finding kind with hand-built inputs.
2. THE Verification_Crate SHALL have proptest properties of at least 256 cases each, tagged `// proves <id>`, for: a ledger built through the real app handlers is clean (V-REP); flipping any one byte of any stored revision's bytes or leaf yields at least one finding (V2); the Report is deterministic (V-REP).
3. THE Verification_Crate SHALL have Service tests with memory adapters for every port, including the call counter for V1 and the header outcomes for V3.
4. THE Verification_Crate SHALL have Postgres tamper tests using `kyrbeis-pg` stores as dev-dependencies, skipped when `DATABASE_URL` is unset, as `kyrbeis-pg` tests do.
5. THE Postgres tamper tests SHALL build the ledger through the real handlers, give each test a fresh ledger id, leave no row that another test cannot decode, and disable triggers only inside the one tampering transaction.
6. THE Postgres tamper tests SHALL build anchor rows from the Fixtures, read by path, with block 358391 as the header.
7. THE proptest runs SHALL persist failure seeds to `tests/regressions/<name>.txt`.

### V-LAY: Files and layering

**User Story:** As a maintainer, I want the new crate to respect the architecture, so that nothing moves.

#### Acceptance Criteria

1. THE Domain SHALL contain no IO and no async code, and THE Service SHALL depend only on ports.
2. THE Verification_Crate SHALL add no new storage code.
3. THE Service SHALL be a query: it returns a Report or an error and writes nothing.
4. THE files of Existing_Crates, `skeleton/vectors/vectors.json` and `skeleton/packages` SHALL remain unchanged, except for the workspace member line in the root `Cargo.toml`.
5. THE `kyrbeis-pg` and `kyrbeis-mirror` crates SHALL appear in the Verification_Crate only as dev-dependencies.
6. THE new source and test files SHALL each stay at or under 280 lines.
7. THE Verification_Crate docs SHALL say "without being detected" and "once confirmed", and SHALL use the language steering terms.
