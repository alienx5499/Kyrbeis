# Requirements Document

## Introduction

This feature gives the anchoring worker real Bitcoin data and a public place for digests. `kyrbeis-btc-headers` implements the existing `BitcoinHeaders` port by asking two independent public sources and refusing to answer when they differ, so no single website decides a confirmation. `kyrbeis-mirror` implements a new `Mirror` port that publishes every digest to an append-only public record, so deleting digests inside the database is detectable. Kyrbeis detects tampering; it does not prevent it.

Wiring the Mirror into the worker or the API, and the verification report on the mirror, are out of scope.

## Glossary

- **Headers_Crate**: `skeleton/crates/kyrbeis-btc-headers`. **Pure_Part**: its code with no IO and no async. **Http_Feature**: the cargo feature `http`, off by default.
- **Mirror_Crate**: `skeleton/crates/kyrbeis-mirror`. **Mirror_Port**: the `Mirror` trait and `MirrorEntry` type in `kyrbeis-anchoring/src/app/mirror.rs`.
- **Header_Source**: the `HeaderSource` trait: one website's answer for a height. **Esplora_Source**: its HTTP adapter for Esplora-style APIs.
- **Dual_Source**: `DualSourceHeaders`, which implements `BitcoinHeaders` over two Header_Sources.
- **Header**: the 80 bytes of a Bitcoin block header. **Block_Hash**: double sha256 of the Header, in reversed (explorer) byte order. **Merkle_Root**: Header bytes 36 to 68, kept in raw Header order.
- **Target_Bits**: the `nBits` field of the Header (bytes 72 to 76, little endian), which encodes the proof-of-work target.
- **Mirror_Entry**: `{ ledger, digest_id, tree_size, root, issued_at, ots }`, where `ots` is `Option<Vec<u8>>`.
- **Dir_Mirror**: the file-system Mirror adapter. **Git_Mirror**: the GitHub Mirror adapter, behind the Http_Feature.
- **Fixture_Block**: Bitcoin block 358391, in `tests/fixtures/block-358391.hex` of the Headers_Crate.

## Requirements

### HDR-1: Crates and layering

#### Acceptance Criteria

1. THE Headers_Crate SHALL depend among workspace crates only on `kyrbeis-anchoring` and `kyrbeis-ledger`, and THE Mirror_Crate SHALL depend among workspace crates only on `kyrbeis-anchoring` and `kyrbeis-ledger`.
2. THE Pure_Part SHALL contain no IO and no async code.
3. THE Headers_Crate and THE Mirror_Crate SHALL use `reqwest` with rustls and `tokio` only behind the Http_Feature, and SHALL NOT depend on openssl.
4. THE `kyrbeis-hash`, `kyrbeis-ledger`, `kyrbeis-ots` and `kyrbeis-pg` crates, `skeleton/vectors/vectors.json` and `skeleton/packages` SHALL remain unchanged.
5. THE `kyrbeis-anchoring` crate SHALL change only by adding the file `src/app/mirror.rs`, a test file, and one `pub mod mirror;` line in `src/app/mod.rs`.
6. THE new files SHALL each stay at or under 280 lines, and the two new crates SHALL join the workspace through the `skeleton/crates/*` glob.

### HDR-2: Header parsing

#### Acceptance Criteria

1. WHEN 80 bytes are given, THE Pure_Part SHALL return the Block_Hash and the Merkle_Root of that Header.
2. THE Pure_Part SHALL return the Merkle_Root in raw Header order, unreversed.
3. THE Pure_Part SHALL return the Block_Hash in explorer order as `BlockHeader.block_hash`.
4. WHEN the Fixture_Block hex is parsed, THE Pure_Part SHALL return the Block_Hash `000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319` in explorer order and the Merkle_Root `007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a`.

### HDR-3: H1 Header acceptance

#### Acceptance Criteria

1. IF the input is not exactly 80 bytes, THEN THE Pure_Part SHALL return a typed length error.
2. IF the Block_Hash computed from the Header differs from the Block_Hash the Header_Source named for that height, THEN THE Pure_Part SHALL return a typed hash-mismatch error.
3. IF the computed Block_Hash, read as a 256-bit number, is greater than the target encoded in Target_Bits, THEN THE Pure_Part SHALL return a typed proof-of-work error.
4. IF Target_Bits encode a negative, zero or overflowing target, THEN THE Pure_Part SHALL return the proof-of-work error.
5. FOR ALL byte strings, THE Pure_Part SHALL return a value or a typed error and never panic (property, 256 cases).
6. WHEN a Header passes HDR-3.1 to HDR-3.4, THE Pure_Part SHALL return it as a `BlockHeader`.

### HDR-4: Esplora source

#### Acceptance Criteria

1. THE Header_Source trait SHALL return `Result<Option<BlockHeader>, AppError>` for a height, and THE Dual_Source SHALL use sources through that trait only.
2. WHEN `header(h)` runs, THE Esplora_Source SHALL request `GET {base}/api/block-height/{h}` and read the Block_Hash as text.
3. WHEN that request answers 404, THE Esplora_Source SHALL return `Ok(None)`.
4. WHEN a Block_Hash is read, THE Esplora_Source SHALL request `GET {base}/api/block/{hash}/header`, decode 160 hex characters into a Header, and apply HDR-3 with the named Block_Hash.
5. THE Esplora_Source SHALL default to the bases `https://mempool.space` and `https://blockstream.info`, and SHALL accept any base given at construction.
6. THE Esplora_Source SHALL apply a request timeout and a response size cap, both set at construction, and return a typed error above them.
7. IF a response is not 200 or 404, is not valid text or hex, or has the wrong length, THEN THE Esplora_Source SHALL return an error.
8. THE error text of the Esplora_Source SHALL hold no URL, body or header value.

### HDR-5: H2 Dual-source agreement

#### Acceptance Criteria

1. WHEN `header(h)` runs, THE Dual_Source SHALL ask both Header_Sources.
2. WHEN both sources return the same `Some(header)`, THE Dual_Source SHALL return it.
3. WHEN both sources return `None`, THE Dual_Source SHALL return `Ok(None)`.
4. IF one source returns `None` and the other `Some`, or the two return different headers, THEN THE Dual_Source SHALL return a header-disagreement error.
5. IF either source returns an error, THEN THE Dual_Source SHALL return an error.
6. THE Dual_Source SHALL return a value built from one source alone in no case.
7. THE Dual_Source SHALL use distinct fixed error text for a disagreement and for a source failure.

### HDR-6: Error mapping

#### Acceptance Criteria

1. THE Headers_Crate SHALL have a typed error enum and SHALL convert it to `AppError::Store` with a short fixed text per variant.
2. THE fixed text SHALL hold no URL, no response body and no source hex.

### MIR-1: Mirror port

#### Acceptance Criteria

1. THE Mirror_Port SHALL define `Mirror` with `publish(entry)` and `entries(ledger)`, and `entries` SHALL return entries in ascending `tree_size` order.
2. THE Mirror_Port SHALL define `MirrorEntry` with the fields of the glossary, using `LedgerId`, `DigestId` and `Hash` from `kyrbeis-ledger`.
3. THE Mirror_Port SHALL return `AppError::Store` with a short fixed text per error.

### MIR-2: M1 Append-only publishing

#### Acceptance Criteria

1. IF the `tree_size` of a published entry is not greater than the ledger's last published `tree_size`, and the entry is not allowed by MIR-2.2 or MIR-3.1, THEN THE Mirror SHALL return a clear error and change nothing.
2. WHEN the published entry equals the ledger's latest entry in every field, THE Mirror SHALL return success and change nothing.
3. FOR ALL random publish sequences, THE entries of a ledger SHALL be strictly increasing by `tree_size` (property, 256 cases).
4. THE Mirror SHALL keep each ledger's entries apart from every other ledger's.

### MIR-3: M2 Adding a proof later

#### Acceptance Criteria

1. WHEN an entry is published with the `tree_size` of an existing entry, equal in every field except that the existing `ots` is `None` and the new `ots` is `Some`, THE Mirror SHALL store the proof.
2. IF a published entry for an existing `tree_size` differs in any other way, including a changed or removed `ots`, THEN THE Mirror SHALL refuse it and change nothing.
3. WHEN a proof is added to an entry that is not the latest, THE Mirror SHALL keep the later entries unchanged.

### MIR-4: Dir_Mirror

#### Acceptance Criteria

1. THE Dir_Mirror SHALL store one JSON line per entry in `{dir}/{ledger}.jsonl`, and the proof bytes of an entry with `ots` in `{dir}/{ledger}/{tree_size}.ots`.
2. THE Dir_Mirror SHALL write hashes in lowercase hex and keep proof bytes out of the JSON line.
3. WHEN the Dir_Mirror writes a file, THE Dir_Mirror SHALL write a temporary file and rename it over the target, so that a crash never leaves a partial line.
4. FOR ALL entries, publishing then calling `entries` SHALL return equal entries (round trip, 256 cases).
5. IF a stored line is not valid JSON or a hash is not 64 lowercase hex characters, THEN `entries` SHALL return an error.
6. THE Dir_Mirror SHALL accept a ledger id only as a single path component and SHALL return an error for an id with a separator or `..`.

### MIR-5: Git_Mirror

#### Acceptance Criteria

1. WHERE the Http_Feature is on, THE Git_Mirror SHALL publish the same JSON line file and `.ots` files as the Dir_Mirror to a GitHub repository through the contents API.
2. WHEN the Git_Mirror writes a file, THE Git_Mirror SHALL first `GET` the current `sha` and then `PUT` the new content with that `sha`, and SHALL send no `sha` for a file that does not exist.
3. THE Git_Mirror SHALL read its configuration only from the environment variables `KYRBEIS_MIRROR_REPO` (`owner/name`) and `KYRBEIS_MIRROR_TOKEN`, and SHALL accept an API base at construction for tests.
4. IF a variable is missing or the repository is not `owner/name`, THEN THE Git_Mirror SHALL return a configuration error that names the variable and holds no value.
5. THE Git_Mirror SHALL send the token only in the `Authorization` header, and SHALL keep it out of logs, error text, `Debug` output, files and commits.
6. THE Git_Mirror SHALL apply MIR-2 and MIR-3 by reading the stored line file before it writes.
7. THE Git_Mirror SHALL apply a request timeout and a response size cap, and its error text SHALL hold no URL, body or header value.

### MIR-6: Honest claims

#### Acceptance Criteria

1. THE Headers_Crate and Mirror_Crate documentation SHALL state that Kyrbeis detects tampering and does not prevent it.
2. THE Headers_Crate documentation SHALL state that agreement shows two websites served the same header with valid proof-of-work, and that no check of the header chain is made.
3. THE Mirror_Crate documentation SHALL state that the mirror helps detect deleted digests only while a party other than the operator keeps its history.

### TST-1: Tests

#### Acceptance Criteria

1. THE tests SHALL be written before the code they test, and each property test SHALL carry a `// proves <id>` comment, run at least 256 cases and keep failure seeds in `tests/regressions/<name>.txt`.
2. THE Headers_Crate tests SHALL include the Fixture_Block with a README naming its two sources, and SHALL use no other invented header.
3. THE Pure_Part tests SHALL cover HDR-2.4, a one-byte change, a wrong length, a Header whose hash misses its Target_Bits, and the property of HDR-3.5.
4. THE Dual_Source tests SHALL use two loopback stubs and no external network, and SHALL cover: sources agree, both missing, one missing, different headers, one source erroring, and a source naming a hash its Header does not match.
5. THE end-to-end test SHALL pass the Fixture_Block through the Dual_Source into the anchoring domain `upgrade` with `kyrbeis-ots/tests/fixtures/confirmed.ots`, read by path, and the anchor SHALL become `Confirmed` at height 358391.
6. THE Mirror tests SHALL cover the round trip of MIR-4.4, MIR-2.1 with nothing written, MIR-2.2, MIR-3.1, MIR-3.2, the property of MIR-2.3 and MIR-4.5, MIR-4.6.
7. THE Git_Mirror tests SHALL use a loopback stub of the contents API, SHALL check that the `PUT` body holds the expected file and the previous `sha`, and SHALL check that the token appears only in the `Authorization` header and never in any error text.
8. THE live tests against `mempool.space` and `blockstream.info` for height 358391 SHALL be marked `#[ignore]` and SHALL NOT run in normal test runs.
