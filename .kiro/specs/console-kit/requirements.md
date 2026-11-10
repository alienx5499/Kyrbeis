# Requirements Document

## Introduction

The console kit (`skeleton/packages/console-kit`) holds the React components for every Kyrbeis screen. It reads a ledger over public GET routes of `kyrbeis-api` and lets a visitor check inclusion proofs in-browser with `@kyrbeis/hash`, not on trust.

The Kit detects tampering; it does not prevent it. Its copy says "without being detected" and "once confirmed", never "immutable". Copy says "ghost"; code, types and test names say "superseded revision".

## Glossary

- **Kit**: The package `@kyrbeis/console-kit`.
- **Api_Client**: The read client in `src/api.ts`, created with a base URL.
- **Api_Error**: The typed error with only `code` and `message`.
- **Fixed_Error**: The error with code `network` and a fixed message.
- **Hash_Package**: `@kyrbeis/hash`.
- **Component**: One of JournalExplorer, RevisionHistory, ProofPath, AnchorBadge, TamperAlarm.
- **Vectors**: `skeleton/vectors/vectors.json` (`merkle.inclusion_proofs` and `merkle.leaves`).
- **Anchor_State**: The `state` of an anchor: `requested`, `pending`, `failed` or `confirmed`.
- **Finding_Kind**: The `kind` of a tamper finding, as in `report.rs`.
- **Tokens**: The design-token file `src/tokens.ts`.
- **Source_Files**: Every `.ts` and `.tsx` file in Kit `src`.
- **Live_Region**: An element with `aria-live`.

## Requirements

### C1: Read-only client without credentials

**User Story:** As a visitor, I want the Kit to only read, so that it cannot change a ledger.

#### Acceptance Criteria

1. THE Api_Client SHALL offer one method for each of these GET routes and no other: document, history, digests, inclusion proof, consistency proof, anchor, verify, health.
2. THE Api_Client SHALL send every request with method GET and without an `Authorization` header.
3. THE Api_Client SHALL take the base URL as an argument and SHALL NOT read it from a global, environment variable or cookie.
4. THE Kit SHALL hold no token, and no Source_File SHALL contain `Authorization`.
5. THE Api_Client SHALL declare response types mirroring the JSON in `skeleton/crates/kyrbeis-api/src/json` field for field, with hashes as hex strings.

### C2: Errors and untrusted text

**User Story:** As a visitor, I want server text treated as data, so that no reply runs code in my page.

#### Acceptance Criteria

1. IF the API replies with a JSON body `{ error, message }` on a non-success status, THEN THE Api_Client SHALL throw an Api_Error carrying that `error` as `code` and that `message`, and nothing else.
2. IF the request fails at the network level, or the reply body is not JSON, THEN THE Api_Client SHALL throw the Fixed_Error.
3. THE Kit SHALL render every response value as React text; no Source_File SHALL contain `dangerouslySetInnerHTML`.
4. WHEN the Kit builds a link from a response value, THE Kit SHALL use only a 64-character hex block hash on `https://mempool.space/block/`.

### C3: Proof checked in the browser

**User Story:** As an auditor, I want my browser to recompute the proof, so that I need not trust the server.

#### Acceptance Criteria

1. WHEN ProofPath receives a revision, an inclusion proof and a digest, THE ProofPath SHALL call `verifyInclusion` from the Hash_Package with the leaf, proof (`leaf_index`, `tree_size`, decoded `path`) and digest root.
2. WHEN `verifyInclusion` returns true and the proof and digest `tree_size` are equal, THE ProofPath SHALL show "Verified in your browser".
3. IF `verifyInclusion` returns non-true or throws, THEN THE ProofPath SHALL show a failed state naming the mismatch: the leaf, a path node, or the root.
4. IF the revision leaf hash differs from the proof `leaf_hash`, THEN THE ProofPath SHALL show the failed state naming the leaf.
5. IF a proof or digest hash is not 64 hex characters, THEN THE ProofPath SHALL show the failed state naming it.
6. THE ProofPath SHALL ignore any server "valid" flag and list path nodes in hex.
7. FOR ALL flips of one byte in the leaf, any path node or the root of a valid proof, THE ProofPath SHALL show the failed state (proves C3).

### C4: Revision history with ghost rows

**User Story:** As a reviewer, I want every version in view, so that I see what was replaced.

#### Acceptance Criteria

1. WHEN RevisionHistory receives the revisions of a document, THE RevisionHistory SHALL list all of them, newest first.
2. THE RevisionHistory SHALL draw each superseded revision as a faded ghost row and the current revision solid.
3. THE RevisionHistory SHALL show on each row the version, time, actor and reason from `canonical.meta`, and "No reason given" when the reason is null.
4. WHEN a revision has `deleted` true, THE RevisionHistory SHALL mark the row as a deletion.
5. WHEN the user activates a row, THE RevisionHistory SHALL call `onSelect` with that revision.

### C5: Anchor state

**User Story:** As a visitor, I want to see anchor progress, so that I know when a digest is confirmed.

#### Acceptance Criteria

1. THE Api_Client SHALL type `bitcoin_height`, `bitcoin_block_hash` and `proof_hex` as present only when the Anchor_State is `confirmed`.
2. WHEN the Anchor_State is `requested`, `pending` or `failed`, THE AnchorBadge SHALL show that state in words.
3. WHEN the Anchor_State is `confirmed` and `bitcoin_height` is a number and `bitcoin_block_hash` is 64 hex characters, THE AnchorBadge SHALL show "Confirmed at block N" (N the height), linked to `https://mempool.space/block/` plus the block hash.
4. IF the Anchor_State is `confirmed` and the height or block hash is missing or malformed, THEN THE AnchorBadge SHALL show a failed state, not "Confirmed".
5. IF the Anchor_State is not `confirmed`, THEN THE AnchorBadge SHALL NOT show the word "Confirmed".

### C6: Tamper findings

**User Story:** As an owner, I want findings in plain words, so that I see where history no longer matches.

#### Acceptance Criteria

1. THE Api_Client SHALL type a report with `findings`, `incomplete`, `truncated`, `clean` and `complete`.
2. WHEN TamperAlarm receives findings, THE TamperAlarm SHALL list one plain-words item per finding.
3. THE TamperAlarm SHALL name for `revision_altered` the seq, table, document and version; for `revision_missing` and `revision_injected` the seq; for `digest_mismatch` and `anchor_missing` the digest id; for `digest_missing` the tree size; for `tip_regressed` the mirrored and stored sizes; for `anchor_mismatch` the digest id and the Bitcoin height.
4. IF a finding has an unknown kind, THEN THE TamperAlarm SHALL list it as unknown, with the kind as text.
5. WHEN the report is clean, THE TamperAlarm SHALL show a calm "History matches".
6. WHEN `complete` is false or `truncated` is true, THE TamperAlarm SHALL show a note that some checks were incomplete, giving each reason in words.
7. WHILE the report is not complete, THE TamperAlarm SHALL NOT show "History matches".

### C7: Journal explorer

**User Story:** As a visitor, I want to browse a ledger, so that I can pick a revision and check it.

#### Acceptance Criteria

1. WHEN JournalExplorer is given an Api_Client and a ledger name, THE JournalExplorer SHALL list that ledger's digests, each with `tip_seq`, `tree_size`, issue time and root in hex.
2. WHEN the user enters a table and document id, THE JournalExplorer SHALL show that document's RevisionHistory.
3. WHEN the user picks a revision, THE JournalExplorer SHALL fetch its inclusion proof for the picked digest and show the ProofPath and AnchorBadge.
4. THE JournalExplorer SHALL show the ledger's TamperAlarm.
5. IF a request fails, THEN THE JournalExplorer SHALL show the error state of the failed part and keep the other parts usable.

### C8: States and accessibility

**User Story:** As a keyboard or screen reader user, I want every part to work for me.

#### Acceptance Criteria

1. THE Kit SHALL give each Component an empty, loading and error state, the last showing only an Api_Error or the Fixed_Error.
2. THE Kit SHALL make every control keyboard-reachable, with a visible focus ring.
3. WHEN ProofPath, AnchorBadge or TamperAlarm changes its result, THE Component SHALL announce it in a Live_Region.
4. THE Tokens SHALL give text and controls a contrast ratio of at least 4.5 to 1 in the light and dark theme.
5. WHILE the user prefers reduced motion, THE Kit SHALL run no animation or transition.
6. THE Kit SHALL show a named copy button beside every hex value.

### C9: Design tokens and visual design

**User Story:** As a visitor, I want a calm console, so that proofs feel trustworthy.

#### Acceptance Criteria

1. THE Tokens SHALL define colours, spacing, a type scale and radii for a light and a dark theme; every Component SHALL take these values from the Tokens only.
2. THE Kit SHALL set hex values in a monospace font and wrap them without horizontal scroll at 320 px width.
3. THE Kit SHALL express ghost rows with reduced opacity and dashed borders and no spooky decoration.
4. THE Kit SHALL show success in a calm colour and failure in a distinct warning colour, each with an icon and words.
5. THE Kit SHALL get a visual design pass reviewed in both themes.

### C10: Steering fix for the API host

**User Story:** As a maintainer, I want steering to match the deploy plan.

#### Acceptance Criteria

1. THE API host line in `.kiro/steering/tech.md` SHALL name Render instead of Fly.io, matching `.kiro/steering/deploy.md`.

### C11: Listen address in the example environment

**User Story:** As an operator, I want every variable listed, so that I can configure the API.

#### Acceptance Criteria

1. THE file `.env.example` SHALL list `KYRBEIS_API_ADDR=` with an empty value.
2. THE `.env.example` check in `skeleton/crates/kyrbeis-api/tests/config.rs` SHALL expect `KYRBEIS_API_ADDR` with an empty value.

### C12: Package, tests and limits

**User Story:** As a maintainer, I want the Kit built like the other packages.

#### Acceptance Criteria

1. THE Kit SHALL be named `@kyrbeis/console-kit`, use React 19 and TypeScript, depend on the Hash_Package through the pnpm workspace, and have the scripts `test` and `typecheck` as it does.
2. THE Kit SHALL use vitest, `@testing-library/react`, jsdom and fast-check as dev dependencies and import nothing from Next.js.
3. THE Kit SHALL keep every file at 280 lines or fewer, one Component per file.
4. THE Kit SHALL leave every Rust crate, the Vectors, `skeleton/packages/hash` and `.kiro/agents` unchanged, except the C11 `config.rs` check.
5. THE Kit SHALL contain no secret-looking value.

### C13: Named tests

**User Story:** As a maintainer, I want each rule backed by a test.

#### Acceptance Criteria

1. THE Kit SHALL have the test `proof_path_shows_verified_for_valid_proof`, over every `merkle.inclusion_proofs` entry (C3).
2. THE Kit SHALL have the test `proof_path_shows_failed_for_flipped_byte` (C3).
3. THE Kit SHALL have a fast-check property test of C3.7, 256 runs, commented `// proves C3`.
4. THE Kit SHALL have the tests `anchor_badge_pending_then_confirmed` and `anchor_badge_never_confirmed_without_height` (C5).
5. THE Kit SHALL have the test `revision_history_fades_superseded_rows` (C4).
6. THE Kit SHALL have the tests `tamper_alarm_names_each_finding_kind` and `tamper_alarm_clean_and_incomplete_states` (C6).
7. THE Kit SHALL have the tests `api_client_maps_error_body` (C2) and `api_client_never_sends_authorization` (C1), using a fake fetch.
8. THE Kit SHALL have a test that each Component renders its three states (C8.1).
9. THE Kit SHALL have a test of C2.3 and C12.3 over the Source_Files.
