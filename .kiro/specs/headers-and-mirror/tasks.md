# Implementation Plan: Headers and Mirror

## Overview

Language is Rust, as in the design. Per task: write its tests, then the code that satisfies them. At the end of each task run only that task's test targets once (for example `cargo test -p kyrbeis-btc-headers --test <name>`, add `--features http` for stub tests) and move on. A run that returns -1 with no output is a timeout: continue. No extra re-runs and no waiting checkpoints. Property tests are required (TST-1.1): 256 cases, `// proves <id>`, seeds in `tests/regressions/`. Task 12 holds all workspace-wide checks. **Execution stops before task 12.**

## Tasks

- [x] 1. Scaffold crates
  - [x] 1.1 Create `kyrbeis-btc-headers` with Cargo.toml, module tree, `tests/regressions/`
    - Feature `http` (reqwest 0.12 rustls, tokio) off by default, `[[test]] required-features` for stub tests, no openssl; deps only `kyrbeis-anchoring`, `kyrbeis-ledger`, `sha2`
    - _Requirements: HDR-1.1, HDR-1.3, HDR-1.6_
  - [x] 1.2 Create `kyrbeis-mirror` the same way
    - Deps add `serde`, `serde_json`; `http` adds `base64`; dev `tempfile`
    - _Requirements: HDR-1.1, HDR-1.3, HDR-1.6_

- [x] 2. Fixture
  - [x] 2.1 Add `kyrbeis-btc-headers/tests/fixtures/block-358391.hex` and `README.md`
    - Always create `block-358391.hex` with exactly this one line (80 bytes, 160 hex characters, no whitespace): `02000000b96394585a281b7e5f438fd1c9ed492645a1fd61cb3802040000000000000000007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a1e376755f58616186272def6`
    - Expected block hash (explorer order): `000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319`
    - Expected merkle root (raw header order): `007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a`
    - The README names the two sources, mempool.space and blockstream.info, and the offset of the root inside `confirmed.ots`
    - _Requirements: TST-1.2_

- [x] 3. Headers pure part
  - [x] 3.1 `error.rs`, `hexutil.rs`, `header.rs`
    - Tests first: `fixture_block.rs` (HDR-2.4 hash and root), `errors.rs` (fixed text per variant, no URL or hex)
    - _Requirements: HDR-2.1, HDR-2.2, HDR-2.3, HDR-2.4, HDR-6.1, HDR-6.2_
  - [x] 3.2 Property test: header fields
    - **Property 1: Header fields**
    - **Validates: Requirements HDR-2.1, HDR-2.2, HDR-2.3**
  - [x] 3.3 `pow.rs`
    - Tests first: `props_pow.rs` with negative, zero and overflow examples
    - _Requirements: HDR-3.3, HDR-3.4_
  - [x] 3.4 Property test: target decoder against an independent model
    - **Property 2: The target decoder agrees with an independent model**
    - **Validates: Requirements HDR-3.3, HDR-3.4**
  - [x] 3.5 `accept.rs`
    - Tests first: `fixture_block.rs` additions (one-byte change, wrong length, hash missing its bits), `props_accept.rs`
    - _Requirements: HDR-3.1, HDR-3.2, HDR-3.6, TST-1.3_
  - [x] 3.6 Property test: acceptance matches an oracle
    - **Property 3: Acceptance matches an oracle**
    - **Validates: Requirements HDR-3.2, HDR-3.3, HDR-3.6**
  - [x] 3.7 Property test: acceptance never panics
    - **Property 4: Acceptance never panics**
    - **Validates: Requirements HDR-3.1, HDR-3.5**
  - [x] 3.8 `agree.rs`
    - Tests first: `props_agree.rs`
    - _Requirements: HDR-5.2, HDR-5.3, HDR-5.4, HDR-5.5, HDR-5.7_
  - [x] 3.9 Property test: dual agreement
    - **Property 5: Dual agreement**
    - **Validates: Requirements HDR-5.2, HDR-5.3, HDR-5.4, HDR-5.5, HDR-5.6**

- [x] 4. Source trait and dual
  - [x] 4.1 `source.rs` and `dual.rs`
    - Tests first: `dual_fake.rs` with in-test `HeaderSource` implementations: both asked, order a then b, never one source alone
    - _Requirements: HDR-4.1, HDR-5.1, HDR-5.6_

- [x] 5. Esplora source (feature `http`)
  - [x] 5.1 `esplora.rs`
    - Tests first: `esplora_stub.rs` on a loopback stub: paths, 404 gives `None`, bad status, bad hex, wrong length, oversize, timeout, error text without URL or body
    - _Requirements: HDR-4.2, HDR-4.3, HDR-4.4, HDR-4.5, HDR-4.6, HDR-4.7, HDR-4.8_
  - [x] 5.2 Dual over two loopback stubs
    - Test: `dual_stub.rs` with the six TST-1.4 cases (agree, both missing, one missing, different headers, one erroring, named hash mismatch)
    - _Requirements: HDR-5.1, HDR-5.7, TST-1.4_

- [x] 6. End to end and live tests
  - [x] 6.1 `e2e_upgrade.rs`
    - Fixture_Block through two stubs and `DualSourceHeaders` into anchoring `domain::upgrade` with `confirmed.ots` read by path; anchor is `Confirmed` at 358391
    - _Requirements: TST-1.5_
  - [x] 6.2 `live_headers.rs`, marked `#[ignore]`
    - _Requirements: TST-1.8_

- [x] 7. Mirror port
  - [x] 7.1 `kyrbeis-anchoring/src/app/mirror.rs`, one `pub mod mirror;` line
    - Test first: `anchoring/tests/mirror_port.rs` (entries ascending, fixed `AppError::Store` text)
    - _Requirements: MIR-1.1, MIR-1.2, MIR-1.3, HDR-1.5_

- [x] 8. Mirror pure part
  - [x] 8.1 `error.rs` and `ledger_name.rs`
    - Tests first: examples for separators, `..`, NUL, length, `.jsonl` suffix rule
    - _Requirements: MIR-4.6, MIR-5.4_
  - [x] 8.2 `codec.rs`
    - Tests first: `props_codec.rs`, plus non-increasing sizes and unknown fields refused
    - _Requirements: MIR-4.1, MIR-4.2, MIR-4.5_
  - [x] 8.3 Property test: line codec round trip
    - **Property 6: Line codec round trip**
    - **Validates: Requirements MIR-4.1, MIR-4.2**
  - [x] 8.4 Property test: bad lines are refused
    - **Property 7: Bad lines are refused**
    - **Validates: Requirements MIR-4.5**
  - [x] 8.5 `decide.rs`
    - Test first: `decide_table.rs`, one example per row
    - _Requirements: MIR-2.1, MIR-2.2, MIR-3.1, MIR-3.2, TST-1.6_

- [x] 9. MemoryMirror and DirMirror
  - [x] 9.1 `memory.rs`
    - Tests first: `props_dir.rs` model helper and memory cases
    - _Requirements: MIR-2.4, MIR-1.1_
  - [x] 9.2 `fs_atomic.rs`
    - Test first: `dir_atomic.rs` (no `.tmp` left, stale temp does not block)
    - _Requirements: MIR-4.3_
  - [x] 9.3 `dir.rs`
    - Tests first: `props_dir.rs` against the model; proof file written before line file
    - _Requirements: MIR-2.1, MIR-2.2, MIR-3.1, MIR-3.2, MIR-3.3, MIR-4.1, MIR-4.4_
  - [x] 9.4 Property test: strictly increasing and matches model
    - **Property 8: Publishing keeps entries strictly increasing and matches a model**
    - **Validates: Requirements MIR-2.3, MIR-2.4, MIR-3.1**
  - [x] 9.5 Property test: refused publishes change nothing
    - **Property 9: Refused publishes change nothing**
    - **Validates: Requirements MIR-2.1, MIR-3.2**
  - [x] 9.6 Property test: round trip through the directory
    - **Property 10: Round trip through the directory**
    - **Validates: Requirements MIR-4.4**
  - [x] 9.7 Property test: adding a proof leaves later entries alone
    - **Property 11: Adding a proof leaves later entries alone**
    - **Validates: Requirements MIR-3.3**
  - [x] 9.8 Property test: ledger names are single path components
    - Test file `props_ledger_name.rs`, including `DirMirror` writing only inside its directory
    - **Property 12: Ledger names are single path components**
    - **Validates: Requirements MIR-4.6**

- [x] 10. GitMirror (feature `http`)
  - [x] 10.1 `secret.rs` and `git_config.rs`
    - Tests first: missing variable and bad `owner/name` name only the variable; `Debug` hides the token
    - _Requirements: MIR-5.3, MIR-5.4, MIR-5.5_
  - [x] 10.2 `git.rs`
    - Tests first: `git_stub.rs` on a loopback contents API: no `sha` on first write, stub `sha` on second, `PUT` body content, no `PUT` on a refused publish, token only in `Authorization`, never in error text; timeout and size cap
    - _Requirements: MIR-5.1, MIR-5.2, MIR-5.5, MIR-5.6, MIR-5.7, TST-1.7_

- [x] 11. Docs and layering
  - [x] 11.1 Crate docs and `docs.rs` tests in both crates
    - Detects-not-prevents (MIR-6.1), two-website agreement without chain check (MIR-6.2), mirror helps only while another party keeps history (MIR-6.3)
    - _Requirements: MIR-6.1, MIR-6.2, MIR-6.3_
  - [x] 11.2 `layering.rs` in both crates
    - Manifest deps, pure files free of IO and async, no openssl (`cargo tree -i openssl`), file length
    - _Requirements: HDR-1.1, HDR-1.2, HDR-1.3, HDR-1.6_

- [x] 12. Final checks
  - Not run during task execution; execution stops before this task.
  - `docker compose up` for the database; `cargo test --workspace` with `DATABASE_URL` set; run the workspace tests a second time on the same database
  - `cargo clippy --workspace --all-targets -- -D warnings`; the same with `--features http` for the two new crates; `cargo fmt --check`
  - Line counts: every new file at most 280
  - `git diff` empty for `kyrbeis-hash`, `kyrbeis-ledger`, `kyrbeis-ots`, `kyrbeis-pg`, `skeleton/vectors/vectors.json`, `skeleton/packages`; `kyrbeis-anchoring` changed only by `app/mirror.rs`, one test file and one `pub mod` line
  - Run the Reviewer agent
  - _Requirements: HDR-1.4, HDR-1.5, HDR-1.6, TST-1.1_

## Notes

- Property tests are required, so no sub-task is marked optional.
- Each property test carries `// proves <id>` and keeps seeds in `tests/regressions/`.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1", "1.2"] },
    { "id": 1, "tasks": ["2.1"] },
    { "id": 2, "tasks": ["3.1"] },
    { "id": 3, "tasks": ["3.2", "3.3"] },
    { "id": 4, "tasks": ["3.4", "3.5"] },
    { "id": 5, "tasks": ["3.6", "3.7", "3.8"] },
    { "id": 6, "tasks": ["3.9", "4.1"] },
    { "id": 7, "tasks": ["5.1"] },
    { "id": 8, "tasks": ["5.2"] },
    { "id": 9, "tasks": ["6.1", "6.2"] },
    { "id": 10, "tasks": ["7.1"] },
    { "id": 11, "tasks": ["8.1"] },
    { "id": 12, "tasks": ["8.2"] },
    { "id": 13, "tasks": ["8.3", "8.4", "8.5"] },
    { "id": 14, "tasks": ["9.1", "9.2"] },
    { "id": 15, "tasks": ["9.3"] },
    { "id": 16, "tasks": ["9.4", "9.5", "9.6", "9.7", "9.8"] },
    { "id": 17, "tasks": ["10.1"] },
    { "id": 18, "tasks": ["10.2"] },
    { "id": 19, "tasks": ["11.1"] },
    { "id": 20, "tasks": ["11.2"] }
  ]
}
```
