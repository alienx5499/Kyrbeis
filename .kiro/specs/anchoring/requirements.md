# Requirements Document

## Introduction

This feature anchors every ledger digest to Bitcoin through OpenTimestamps (OTS). A worker reads `DigestCreated` events from the outbox, submits each digest root to public calendars, upgrades the receipts, and marks an anchor Confirmed only when a locally checked proof reaches a Bitcoin block header that matches the header source. Once an anchor is confirmed, rewriting the journal up to that digest cannot happen without being detected. Kyrbeis detects tampering; it does not prevent it.

Real Bitcoin header adapters, HTTP, the public mirror and verification reports are out of scope.

## Glossary

- **Anchoring_Crate**: `skeleton/crates/kyrbeis-anchoring`. **Domain**: its `src/domain`, pure code. **App**: its `src/app`, ports, worker and memory adapters.
- **Ots_Crate**: `skeleton/crates/kyrbeis-ots`. **Parser**: its `.ots` reader. **Calendar_Client**: its HTTPS client.
- **Pg_Crate**: `skeleton/crates/kyrbeis-pg`. **Anchor_Store**: the port. **Pg_Anchor_Store**: its Postgres implementation.
- **Anchor**: one per digest; fields `digest_id`, `root`, `state`, `version`.
- **Anchor_State**: `Requested`, `Pending { receipts }`, `Confirmed { bitcoin_height, bitcoin_block_hash, proof_bytes }`, `Failed { reason }`.
- **Receipt**: the bytes a calendar returned for a submitted root, kept verbatim.
- **Proof**: detached `.ots` bytes. **Attestation**: a proof leaf, either pending (calendar URL) or Bitcoin block header (with a height).
- **Headers_Port**: `BitcoinHeaders`, `header(height)` returning the merkle root of that Bitcoin block.
- **Worker**: `AnchorWorker`. **Tick**: one `tick` call.
- **Retry_Budget**: configured maximum attempts and maximum age before an anchor may become Failed.
- **Submission_Gap**: one hour per ledger between new submissions.
- **Fixtures**: files in `kyrbeis-ots/tests/fixtures`.

## Requirements

### ANC-1: Crates and layering

#### Acceptance Criteria

1. THE Anchoring_Crate SHALL depend only on `kyrbeis-ledger` and `kyrbeis-hash` among workspace crates.
2. THE Domain SHALL contain no IO and no async code, and THE App SHALL use ports only.
3. THE Ots_Crate SHALL use `reqwest` with rustls and SHALL NOT depend on openssl.
4. THE Pg_Crate changes SHALL be new files (`migrations/0002_anchors.sql`, the anchor store) plus export lines in `lib.rs`.
5. THE files of `kyrbeis-hash`, `kyrbeis-ledger`, `skeleton/vectors/vectors.json` and `skeleton/packages` SHALL remain unchanged.
6. THE new source files SHALL each stay at or under 280 lines, and the new crates SHALL join the Cargo workspace.

### ANC-2: Anchor lifecycle and events

#### Acceptance Criteria

1. WHEN `request(digest)` runs, THE Domain SHALL create an Anchor in `Requested` and emit `AnchorRequested`.
2. WHEN `record_submission(receipts)` runs on a `Requested` anchor with at least one receipt, THE Domain SHALL move it to `Pending` and emit `AnchorPending`.
3. WHEN `upgrade(result)` carries a verified proof on a `Pending` anchor, THE Domain SHALL move it to `Confirmed` and emit `AnchorConfirmed`.
4. WHEN `mark_failed(reason)` is allowed by ANC-6, THE Domain SHALL move the anchor to `Failed` and emit `AnchorFailed`.
5. IF a command is invalid for the current state, THEN THE Domain SHALL return a typed error and keep the anchor unchanged.
6. IF `record_submission` receives no receipt, THEN THE Domain SHALL return a typed error.

### ANC-3: A1 root binding

#### Acceptance Criteria

1. THE Domain SHALL keep an Anchor's `root` equal to the root of the digest it was requested for through every state.
2. IF a command carries a result for a different root, THEN THE Domain SHALL reject it.

### ANC-4: A2 Confirmed is terminal

#### Acceptance Criteria

1. WHILE an anchor is `Confirmed`, THE Domain SHALL reject every command with a typed error and leave the anchor unchanged.
2. FOR ALL random sequences of commands, once an anchor is `Confirmed`, its state SHALL equal its state at confirmation (property, 256 cases).

### ANC-5: A3 Confirmation needs a verified proof

#### Acceptance Criteria

1. THE Domain SHALL confirm an anchor only from a proof that, run from the anchor's root, reaches a Bitcoin block-header attestation whose computed merkle root equals the Headers_Port value for that attestation's height.
2. IF the proof verifies but the Headers_Port value for that height differs or is unavailable, THEN THE Domain SHALL refuse confirmation and keep the anchor `Pending`.
4. FOR ALL random command sequences, an anchor reaching `Confirmed` SHALL have a proof that passes ANC-5.1 (property, 256 cases).
5. WHEN an anchor becomes `Confirmed`, THE Domain SHALL store the proof bytes, height and block hash.

### ANC-6: A4 Failure needs a retry budget

#### Acceptance Criteria

1. THE Anchoring_Crate SHALL take the Retry_Budget as configuration, with no default in the Domain.
2. IF `mark_failed` is called while attempts are below the maximum or age is below the maximum, THEN THE Domain SHALL reject it.
3. WHEN both the attempt count and the age have reached the Retry_Budget, THE Worker SHALL call `mark_failed` with the last error text.
4. WHEN a submission or upgrade attempt fails, THE Worker SHALL add one to that anchor's attempt count.

### ANC-7: Submission policy

#### Acceptance Criteria

1. THE Worker SHALL start at most one new submission per ledger within each Submission_Gap, measured with the Clock port.
2. WHILE the Submission_Gap runs, THE Worker SHALL leave later digests of that ledger `Requested`.
3. WHEN the Submission_Gap has passed, THE Worker SHALL submit the oldest `Requested` anchor of that ledger.

### ANC-8: OTS proof parser

#### Acceptance Criteria

1. THE Parser SHALL read the detached format: magic header, version, file-digest type (sha256), file digest, then the operation tree.
2. THE Parser SHALL support the operations sha256, append and prepend, and the attestations pending (calendar URL) and Bitcoin block header.
3. IF the input has a bad header, unknown operation or attestation, truncation or trailing bytes, THEN THE Parser SHALL return a typed error.
4. THE Parser SHALL return a typed error above fixed maximums for total size, operation count, argument length and tree depth.
5. FOR ALL byte strings, THE Parser SHALL return a value or an error and never panic (property, 256 cases).
6. FOR ALL generated proofs, parse then serialize then parse SHALL give an equal proof (round-trip property, 256 cases).

### ANC-9: OTS proof verification

#### Acceptance Criteria

1. WHEN `verify(proof, root)` runs, THE Ots_Crate SHALL return every attestation reached from `root`, each with its computed message.
2. IF the proof's file digest differs from `root`, THEN THE Ots_Crate SHALL return an error.

### ANC-10: Calendar client

#### Acceptance Criteria

1. WHEN `submit(root)` runs, THE Calendar_Client SHALL send the root to `a.pool.opentimestamps.org` and `b.pool.opentimestamps.org` over HTTPS and return the Receipts of the calendars that answered, bytes verbatim.
2. IF no calendar answers, THEN THE Calendar_Client SHALL return an error.
3. WHEN `upgrade(receipt)` runs and the calendar has no Bitcoin attestation yet, THE Calendar_Client SHALL return `None`.
4. WHEN `upgrade(receipt)` runs and the calendar returns an upgraded proof, THE Calendar_Client SHALL return its bytes without declaring them confirmed.
5. THE Calendar_Client SHALL apply a request timeout and a response size limit, and return a typed error above them.
6. THE Calendar trait SHALL live in the Ots_Crate, and THE App SHALL use it through the trait only.

### ANC-11: Worker tick

#### Acceptance Criteria

1. WHEN a Tick runs, THE Worker SHALL poll `DigestCreated` events, create one anchor per digest id, submit allowed `Requested` anchors, upgrade `Pending` anchors, verify and confirm per ANC-5, and acknowledge each event only after its anchor is saved.
2. WHEN the same `DigestCreated` event is delivered twice, THE Worker SHALL hold one anchor for it and change nothing on the second delivery.
3. IF a calendar or network call fails, THEN THE Worker SHALL log the error, keep the anchor as it was except for ANC-6.4, leave its event unacknowledged while the anchor is `Requested`, and finish the Tick without panic.
4. IF saving an anchor fails the version check, THEN THE Worker SHALL reload the anchor and leave the event unacknowledged until the anchor is saved.

### ANC-12: Ports and memory adapters

#### Acceptance Criteria

1. THE App SHALL define the ports Anchor_Store (get by digest id, save with expected version, list pending), Calendar, Headers_Port, Outbox (poll `DigestCreated`, ack) and Clock.
2. THE App SHALL provide a memory adapter for every port, a fake calendar returning Fixtures receipts, and a fake headers source.
3. IF `save` receives a stale expected version, THEN THE Anchor_Store SHALL return a version conflict error and store nothing.

### ANC-13: Postgres anchor schema

#### Acceptance Criteria

1. THE migration `0002_anchors.sql` SHALL create `anchors(digest_id text primary key references digests, root bytea, state text, receipts bytea, attempts int, bitcoin_height bigint, bitcoin_block_hash bytea, proof bytea, updated_at)` plus `ledger_id`, `version` and `submitted_at` columns that the Worker needs.
2. IF an UPDATE or DELETE targets a row whose state is `confirmed`, THEN THE schema SHALL reject it through a trigger.
3. IF an UPDATE changes `root`, THEN THE schema SHALL reject it through a trigger.
4. THE Pg_Crate documentation SHALL state that a superuser can disable these triggers and that verification finds such tampering.

### ANC-14: Pg_Anchor_Store

#### Acceptance Criteria

1. THE Pg_Anchor_Store SHALL implement the Anchor_Store port with runtime queries and bound parameters.
2. WHEN `save` runs, THE Pg_Anchor_Store SHALL check the expected version in the same statement and return the version conflict error of ANC-12.3 on mismatch.
3. FOR ALL anchors in every state, saving then reading SHALL return an equal anchor (round trip).
4. IF a database call fails, THEN THE Pg_Anchor_Store SHALL return `AppError::Store` with a short fixed message that holds no SQL and no connection string, as in the existing stores.

### ANC-15: Fixtures

#### Acceptance Criteria

1. THE Fixtures SHALL hold one pending `.ots` file and one Bitcoin-confirmed `.ots` file for a known sha256, with the matching block height and merkle root as test constants.
2. THE Fixtures SHALL include a README naming each file's source.

### ANC-16: Tests

#### Acceptance Criteria

1. THE tests SHALL be written before the code they test, and each property test SHALL carry a `// proves ANC-n` comment, run at least 256 cases, and keep seeds in `tests/regressions/`.
2. THE Domain tests SHALL cover ANC-3 to ANC-6 by example, plus ANC-4.2 and ANC-5.4.
3. THE Ots_Crate tests SHALL parse and verify the Fixtures and reject truncated, oversized and garbage input.
4. THE Worker tests SHALL cover: a digest event delivered twice gives one anchor; a calendar down keeps the anchor `Requested` with the event unacknowledged; a `Pending` anchor becomes `Confirmed` with the fixture proof and fixture header; a proof checked against the wrong header height is refused; the Submission_Gap holds.
5. THE Postgres tests SHALL cover the triggers of ANC-13, the round trip of ANC-14.3 and the version check, and WHEN `DATABASE_URL` is not set, each SHALL print "skipped: DATABASE_URL not set" and return.
6. THE live calendar test (submit, then upgrade, against the real pools) SHALL be marked `#[ignore]` and SHALL NOT run in normal test runs.
7. WHERE a test uses a document id, THE test SHALL use a valid UUID.

### ANC-17: Honest claims

#### Acceptance Criteria

1. THE Anchoring_Crate and Ots_Crate documentation SHALL say that history cannot be rewritten without being detected once an anchor is confirmed, and that a pending anchor gives no such protection.
2. THE documentation SHALL state that Kyrbeis detects tampering and does not prevent it.
3. THE documentation SHALL state that confirmation depends on the Headers_Port, whose real sources come later.
