# Design Document

## Overview

`kyrbeis-btc-headers` implements `BitcoinHeaders` over two Esplora sources. `kyrbeis-mirror` implements a new `Mirror` port over a directory and a GitHub repository. Each crate has a pure part and an adapter part. Ids refer to `requirements.md`.

## Checked facts about the existing code

| Question | Finding | Consequence |
|---|---|---|
| Port | `BitcoinHeaders::header(&self, u64) -> Result<Option<BlockHeader>, AppError>`, `async fn` in trait with `allow(async_fn_in_trait)`. | Same style for `HeaderSource` and `Mirror`. |
| `BlockHeader` | `{ merkle_root: Hash, block_hash: Hash }`, `Hash = [u8; 32]`. `domain/upgrade.rs` compares `merkle_root` (raw header order) with the OTS attestation message. | `block_hash` is in explorer order (HDR-2.3). Type unchanged. |
| Ledger types | `AppError::Store(String)`; `LedgerId`/`DigestId` wrap `String`; `Digest { tip_seq, tree_size: u64, root, issued_at: String }`. | `MirrorEntry` copies `tree_size`, `root`, `issued_at`. |
| Feature pattern | `kyrbeis-ots`: `http = ["dep:reqwest","dep:tokio"]`, `reqwest 0.12` rustls, `[[test]] required-features`, bounded `resp.chunk()` read. | Copied for both crates. |
| Stub pattern | `kyrbeis-ots/tests/stub/mod.rs` records `METHOD path` only. | Each crate copies it and also records the raw request head (MIR-5.5, TST-1.7). |

## Decisions

1. **No dependency on `kyrbeis-ots` (HDR-1.1).** The e2e test builds the `Anchor` by struct literal with `Pending { receipts: vec![] }` and slices the root out of `confirmed.ots` (offset noted in the fixture README). The bounded-read helper is repeated per crate.
2. **Append-only logic is written once**, as pure `decide()`, called by `DirMirror`, `GitMirror`, `MemoryMirror` (MIR-2, MIR-3).
3. **The JSON line holds no proof data or flag.** `ots` lives only in `{ledger}/{tree_size}.ots`, so adding a proof rewrites only that file (MIR-3.3).
4. **Append writes `.ots` first, then the line file.** A crash leaves an orphan `.ots`, never a line without its proof.
5. **Mirror adapters reject ledger ids ending in `.jsonl`.** Ledger `a` owns file `a.jsonl`; ledger `a.jsonl` would own directory `a.jsonl/`, a name collision (MIR-4.1, 4.6).
6. **`DualSourceHeaders` awaits both sources in sequence, then calls a pure `agree`.** No runtime in the Pure_Part.

## Architecture

```mermaid
flowchart LR
  DUAL[DualSourceHeaders] -->|HeaderSource| ES1[EsploraSource mempool.space]
  DUAL -->|HeaderSource| ES2[EsploraSource blockstream.info]
  ES1 & ES2 --> ACC[accept_header: parse, hash, pow]
  DUAL -. implements .-> BH[BitcoinHeaders port]
  DIR[DirMirror] & GIT[GitMirror] & MEM[MemoryMirror] --> DEC[decide, codec, ledger_name]
  DIR & GIT & MEM -. implement .-> MP[Mirror port]
```

## Components and Interfaces

### Layout (every file at most 280 lines, HDR-1.6)

| Crate | Pure (no IO, no async) | Adapter |
|---|---|---|
| `kyrbeis-btc-headers` | `lib.rs`, `error.rs`, `hexutil.rs`, `header.rs` (80-byte fields, hashes), `pow.rs` (nBits), `accept.rs`, `agree.rs` (dual combine) | `source.rs` (`HeaderSource` trait), `dual.rs` (async glue), `esplora.rs` (feature `http`) |
| `kyrbeis-mirror` | `lib.rs`, `error.rs`, `ledger_name.rs`, `codec.rs` (line JSON, hex), `decide.rs` | `memory.rs`, `dir.rs`, `fs_atomic.rs`, `git.rs`, `git_config.rs`, `secret.rs` (the last three behind `http`) |
| `kyrbeis-anchoring` (HDR-1.5) | adds `src/app/mirror.rs` and `pub mod mirror;` only | |


### Cargo (HDR-1.3, 1.4)

| Crate | `[dependencies]` | `http` feature adds | Dev |
|---|---|---|---|
| headers | `kyrbeis-anchoring`, `kyrbeis-ledger` (paths), `sha2 0.10` | `reqwest 0.12` (rustls, no defaults), `tokio` (`rt`,`time`) | `proptest`, `tokio` (`rt`,`macros`,`net`,`io-util`,`time`) |
| mirror | the same two, `serde` (derive), `serde_json` | `reqwest`, `tokio`, `base64 0.22` | `proptest`, `tempfile`, `tokio` |

Stub tests declare `[[test]] required-features = ["http"]`. No `openssl` (`layering.rs` runs `cargo tree -i openssl`).

### Headers: types and signatures

```rust
// error.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError { BadLength, HashMismatch, BadPow,                 // HDR-3
    Disagreement, SourceFailed,                                         // HDR-5.7
    Status, BadText, BadHex, Timeout, Oversize, Transport }             // HDR-4
impl From<HeaderError> for AppError { /* AppError::Store(fixed &'static str per variant) */ }

// header.rs  (pure)
pub fn block_hash(h: &[u8; 80]) -> Hash;          // reverse(sha256(sha256(h))), explorer order
pub fn merkle_root(h: &[u8; 80]) -> Hash;         // h[36..68], unreversed
pub fn target_bits(h: &[u8; 80]) -> u32;          // h[72..76] little endian
// pow.rs
pub fn target(bits: u32) -> Result<[u8; 32], HeaderError>;   // BadPow on negative, zero, overflow
// accept.rs
pub fn accept_header(bytes: &[u8], named: &Hash) -> Result<BlockHeader, HeaderError>;
// agree.rs
pub fn agree(a: Result<Option<BlockHeader>, AppError>, b: Result<Option<BlockHeader>, AppError>)
    -> Result<Option<BlockHeader>, HeaderError>;
// source.rs
pub trait HeaderSource { async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError>; }
// dual.rs
pub struct DualSourceHeaders<A, B> { a: A, b: B }
impl<A: HeaderSource, B: HeaderSource> BitcoinHeaders for DualSourceHeaders<A, B> { /* a, then b, then agree() */ }
// esplora.rs (http)
pub const DEFAULT_BASES: [&str; 2] = ["https://mempool.space", "https://blockstream.info"];
pub struct EsploraSource { http: Client, base: String, max_response: usize }
impl EsploraSource { pub fn new(base: String, timeout: Duration, max_response: usize) -> Result<Self, HeaderError>;
                     pub fn defaults(timeout: Duration, max_response: usize) -> Result<[Self; 2], HeaderError>; }
impl HeaderSource for EsploraSource {}
```

`accept_header` order: length (HDR-3.1), recompute hash and compare with `named` (HDR-3.2), `target(bits)` (HDR-3.4), `block_hash <= target` as 32-byte big-endian arrays (HDR-3.3), then build `BlockHeader` (HDR-3.6). The compare is plain slice ordering, valid because both values are big-endian arrays of equal length.

`agree` table (HDR-5):

| a | b | result |
|---|---|---|
| `Err` | any | `SourceFailed` |
| any | `Err` | `SourceFailed` |
| `Ok(None)` | `Ok(None)` | `Ok(None)` |
| `Ok(Some(x))` | `Ok(Some(y))`, `x == y` | `Ok(Some(x))` |
| otherwise | | `Disagreement` |

`EsploraSource::header(h)`: `GET {base}/api/block-height/{h}` (404 gives `Ok(None)`), text must be 64 lowercase hex after trimming trailing whitespace, then `GET {base}/api/block/{hash}/header`, text must be 160 lowercase hex, decode, `accept_header(bytes, &hash)`. Any status other than 200 or 404 is `Status`. No `reqwest::Error` text is kept (HDR-4.8). The body read is the bounded chunk loop of `kyrbeis-ots/src/client.rs`.

### The nBits target algorithm (`pow.rs`, HDR-3.3, 3.4)

Input `bits: u32`. `exp = bits >> 24`, `mant = bits & 0x007f_ffff`, `neg = bits & 0x0080_0000 != 0`.

1. If `mant == 0`, return `BadPow` (zero target).
2. If `neg`, return `BadPow`.
3. If `exp <= 3`: `v = mant >> (8 * (3 - exp))`; if `v == 0` return `BadPow`; write `v` big-endian into the last 4 bytes of a zeroed `[u8; 35]`.
4. Else if `exp > 35`, return `BadPow`. Otherwise write the three mantissa bytes into `buf[35 - exp .. 38 - exp]` of the same `[u8; 35]` (that is `mant * 256^(exp-3)`).
5. If `buf[0..3]` holds a nonzero byte, the value exceeds 256 bits: return `BadPow`. Otherwise return `buf[3..35]`.

The 35-byte buffer turns every shift into an index: no big-integer type, no overflow arithmetic.

### Mirror: port, types, shared logic

```rust
// kyrbeis-anchoring/src/app/mirror.rs   (MIR-1)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirrorEntry { pub ledger: LedgerId, pub digest_id: DigestId, pub tree_size: u64,
                         pub root: Hash, pub issued_at: String, pub ots: Option<Vec<u8>> }
pub trait Mirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError>;
    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError>;  // ascending tree_size
}

// kyrbeis-mirror/src/error.rs
pub enum MirrorError { NotAppend, Conflicting, BadLedgerName, BadLine, BadHash, Io, Config(&'static str), Http, Oversize, Timeout }
impl From<MirrorError> for AppError { /* Store(fixed text); Config text names the variable only */ }

// decide.rs (pure, MIR-2 and MIR-3 in one place)
pub enum Plan { Append, AddProof, NoChange }
pub fn decide(latest: Option<&MirrorEntry>, same_size: Option<&MirrorEntry>, new: &MirrorEntry)
    -> Result<Plan, MirrorError>;
```

`decide` rules, in order:

| Condition | Result |
|---|---|
| `same_size` is `Some(old)` and `old == new` | `NoChange` (MIR-2.2) |
| `same_size` is `Some(old)`, equal in every field but `old.ots == None`, `new.ots == Some` | `AddProof` (MIR-3.1) |
| `same_size` is `Some` otherwise | `Conflicting` (MIR-3.2) |
| `latest` is `None`, or `new.tree_size > latest.tree_size` | `Append` |
| otherwise | `NotAppend` (MIR-2.1) |

Callers take `latest` and `same_size` from the decoded line file and load `ots` for those two only. Adapters write only after `Ok(plan)` (MIR-2.1, 3.2). `Append` writes `.ots` (if any) then the line file; `AddProof` writes the `.ots` only; `NoChange` writes nothing.

`ledger_name.rs`: `pub fn check(l: &LedgerId) -> Result<&str, MirrorError>` accepts 1 to 128 bytes, no `/`, `\`, NUL or control character, not `.` or `..` (MIR-4.6). `DirMirror` and `GitMirror` additionally reject a `.jsonl` suffix (decision 5).

`codec.rs` (pure):
```rust
pub fn encode_line(e: &MirrorEntry) -> String;                       // no ots, no newline
pub fn decode_line(s: &str) -> Result<MirrorEntry, MirrorError>;     // ots = None
pub fn parse_file(text: &str) -> Result<Vec<MirrorEntry>, MirrorError>;  // also rejects non-increasing tree_size
```
Line shape: `{"ledger":..,"digest_id":..,"tree_size":N,"root":"<64 hex>","issued_at":".."}` with a fixed field order, `serde(deny_unknown_fields)`. `root` must be exactly 64 lowercase hex characters or `BadHash` (MIR-4.2, 4.5).

### DirMirror (MIR-4)

```rust
pub struct DirMirror { dir: PathBuf, write: std::sync::Mutex<()> }
impl DirMirror { pub fn new(dir: impl Into<PathBuf>) -> Self }
```
`publish`: check name, take the mutex (serialises read-decide-write in one process; cross-process writers are out of scope and documented), read `{ledger}.jsonl` (missing file means no entries), `parse_file`, pick `latest` and `same_size`, load their `.ots`, `decide`, act. `entries` = `parse_file` plus an `.ots` read per line. The async methods use `std::fs` and contain no `.await`, so the crate needs no runtime outside `http`.

`fs_atomic::write(path, bytes)`: create parent dirs, write `.{file}.tmp` in the same directory, `sync_all`, `rename` over the target, then `sync_all` on the directory (MIR-4.3). A leftover temp file is overwritten by the next write.

### GitMirror (MIR-5, feature `http`)

```rust
pub struct GitConfig { repo: String /* owner/name */, token: Secret, api_base: String }
impl GitConfig { pub fn from_env() -> Result<Self, MirrorError>;                  // KYRBEIS_MIRROR_REPO, KYRBEIS_MIRROR_TOKEN
                 pub fn new(repo: String, token: String, api_base: String) -> Result<Self, MirrorError>; }
pub struct Secret(String);   // Debug prints "Secret(..)"; no Display; no Clone of the inner str outside the header builder
pub struct GitMirror { http: Client, cfg: GitConfig, max_response: usize }
impl GitMirror { pub fn new(cfg: GitConfig, timeout: Duration, max_response: usize) -> Result<Self, MirrorError> }
```
`api_base` defaults to `https://api.github.com`. `from_env` returns `Config("KYRBEIS_MIRROR_REPO")` or `Config("KYRBEIS_MIRROR_TOKEN")` for a missing variable, and `Config("KYRBEIS_MIRROR_REPO")` for a value that is not `owner/name` (MIR-5.4). `GitConfig` implements `Debug` by hand and omits the token.

Flow of `publish` (MIR-5.2, 5.6):

| Step | Request | Notes |
|---|---|---|
| 1 | `GET /repos/{r}/contents/{ledger}.jsonl` | 404 means no entries; else JSON `{sha, content}`, base64 decoded (newlines stripped), `parse_file` |
| 2 | `GET .../contents/{ledger}/{n}.ots` for `latest` and `same_size` | 404 means `ots: None` |
| 3 | `decide` | an `Err` ends here with zero writes |
| 4 | `PUT .../contents/{ledger}/{n}.ots` | body `{message, content}` plus `sha` from a `GET` of that path when it exists (`Append` with proof, `AddProof`) |
| 5 | `PUT .../contents/{ledger}.jsonl` | `Append` only; body carries the `sha` from step 1, or none for a new file |

Every request sends `Authorization: Bearer <token>`, a GitHub `Accept` and a fixed `User-Agent`. The token is read from `Secret` only where that header is built and is never formatted. Commit messages are fixed: `mirror: append N` or `mirror: proof N`. A 409 or 422 on `PUT` maps to `Http` ("mirror write conflict"); a second concurrent writer is unsupported. Responses are read through the bounded loop; `reqwest::Error` is mapped to `Timeout` or `Http` and dropped (MIR-5.7). `entries` runs steps 1 and 2 for every line.

## Data Models

Line file `{dir}/{ledger}.jsonl` (one `encode_line` per entry, `\n` terminated, strictly increasing `tree_size`); proof file `{dir}/{ledger}/{tree_size}.ots` (raw bytes). The Git mirror uses the same relative paths in the repository root.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Esplora and Git adapters are IO and get stub example tests. HDR-6 is a closed set of variants (example test). MIR-2.2, 3.1, 3.2 are `decide` rows covered by P8 and P9.

### Property 1: Header fields

For any 80 bytes, `merkle_root` equals bytes 36 to 68 unchanged and `block_hash` equals the reverse of the double SHA-256 of the input.

**Validates: Requirements HDR-2.1, HDR-2.2, HDR-2.3**

### Property 2: The target decoder agrees with an independent model

For any `bits`, `target(bits)` is `Ok` exactly when mantissa is nonzero, the sign bit is clear and the value fits 256 bits, and then it equals `mant * 256^(exp-3)` from an independent byte-vector model.

**Validates: Requirements HDR-3.3, HDR-3.4**

### Property 3: Acceptance matches an oracle

For any 80-byte header and named hash, `accept_header` returns `Ok` (with the fields of Property 1) if and only if the named hash equals the computed hash and that hash does not exceed the target; `HashMismatch` is reported before `BadPow`.

**Validates: Requirements HDR-3.2, HDR-3.3, HDR-3.6**

### Property 4: Acceptance never panics

For any byte string of any length and any named hash, `accept_header` returns a value or a typed error; a length other than 80 returns `BadLength`.

**Validates: Requirements HDR-3.1, HDR-3.5**

### Property 5: Dual agreement

For any pair of source outcomes, `agree` returns a value only when both are `Ok` and equal, returns `Disagreement` for two unequal `Ok` outcomes, and returns `SourceFailed` whenever either is `Err`; swapping the two inputs gives the same variant.

**Validates: Requirements HDR-5.2, HDR-5.3, HDR-5.4, HDR-5.5, HDR-5.6**

### Property 6: Line codec round trip

For any `MirrorEntry`, `decode_line(encode_line(e))` equals `e` with `ots` set to `None`, and the encoded line contains no uppercase hex and no proof bytes.

**Validates: Requirements MIR-4.1, MIR-4.2**

### Property 7: Bad lines are refused

For any line in which a hash is not 64 lowercase hex characters, or the text is not valid JSON of the line shape, `decode_line` returns an error and never panics.

**Validates: Requirements MIR-4.5**

### Property 8: Publishing keeps entries strictly increasing and matches a model

For any sequence of publishes (appends, stale sizes, repeats, proof additions, conflicting changes) over several ledgers, the entries of each ledger are strictly increasing by `tree_size` after every step, and `DirMirror` and `MemoryMirror` return the same entries as a model written in the test.

**Validates: Requirements MIR-2.3, MIR-2.4, MIR-3.1**

### Property 9: Refused publishes change nothing

For any sequence of publishes, a publish that returns an error leaves every file in the directory byte-identical, including removed or changed `ots`.

**Validates: Requirements MIR-2.1, MIR-3.2**

### Property 10: Round trip through the directory

For any valid entry sequence, publishing every entry and calling `entries` returns equal entries, with `ots` present exactly where it was published.

**Validates: Requirements MIR-4.4**

### Property 11: Adding a proof leaves later entries alone

For any entry sequence and any earlier entry published first without `ots`, publishing it again with `ots` changes only that entry's `.ots` file; every other file is byte-identical.

**Validates: Requirements MIR-3.3**

### Property 12: Ledger names are single path components

For any string, `check` returns `Ok` only if the name is one path component (no separator, not `.` or `..`) and `DirMirror` creates files only inside its directory.

**Validates: Requirements MIR-4.6**

## Error Handling

| Layer | Behavior |
|---|---|
| `HeaderError` to `AppError::Store` | `&'static str` per variant, for example "header disagreement", "header source failed", "header hash mismatch", "header proof of work"; none holds a URL, body or hex (HDR-6) |
| `MirrorError` to `AppError::Store` | the same rule; `Config` text is "missing KYRBEIS_MIRROR_TOKEN" style and holds the variable name only (MIR-5.4) |
| Source errors inside `DualSourceHeaders` | collapsed to `SourceFailed`, so a failing source and a disagreement stay distinct (HDR-5.7) |

## Testing Strategy

Tests come first (TST-1.1). Each property is one `proptest` test with 256 cases, tagged `// proves <id>` and `// Feature: headers-and-mirror, Property N`, seeds in `tests/regressions/<name>.txt`. DirMirror properties use `tempfile`. Header generators use random `nBits` and nonce; target `0x207fffff` yields both passing and failing hashes. The only real header is the Fixture_Block (TST-1.2).

| Test file | Proves |
|---|---|
| `headers/tests/fixture_block.rs` | HDR-2.4, 3.6 on block 358391; one-byte change; wrong length (TST-1.3) |
| `headers/tests/props_header.rs`, `props_pow.rs`, `props_agree.rs` | P1, P3, P4; P2 (plus negative, zero, overflow examples); P5 |
| `headers/tests/errors.rs` | HDR-6: each variant has its fixed text, no URL or hex |
| `headers/tests/esplora_stub.rs` | HDR-4.2 to 4.8: paths, 404, bad status, bad hex, wrong length, oversize, timeout, error text |
| `headers/tests/dual_stub.rs` | HDR-5.1, 5.7 and the six TST-1.4 cases |
| `headers/tests/e2e_upgrade.rs` | TST-1.5: Fixture_Block via two stubs and `DualSourceHeaders` into `domain::upgrade`, `Confirmed` at 358391 |
| `headers/tests/live_headers.rs` | TST-1.8, `#[ignore]` |
| `headers/tests/layering.rs`, `docs.rs` | HDR-1.1 to 1.6 (manifest, pure-file scan, line counts, protected paths, no openssl); MIR-6.1, 6.2 |
| `mirror/tests/props_codec.rs`, `props_dir.rs`, `props_ledger_name.rs` | P6, P7; P8 to P11; P12 |
| `mirror/tests/decide_table.rs` | one example per `decide` row: MIR-2.1, 2.2, 3.1, 3.2 (TST-1.6) |
| `mirror/tests/dir_atomic.rs` | MIR-4.3: no `.tmp` left; a stale temp file does not block the next write |
| `mirror/tests/git_stub.rs` | MIR-5.1 to 5.7 and TST-1.7: no `sha` on first write, stub `sha` on the second, `PUT` body content, no `PUT` on a refused publish, token only in the recorded `Authorization` header, never in error or `Debug` text |
| `mirror/tests/layering.rs`, `docs.rs` | MIR-1, MIR-6.1, 6.3 |
| `anchoring/tests/mirror_port.rs` | MIR-1.1, 1.2; HDR-1.5 diff is one file plus one line |

### Open items

Fetch `block-358391.hex` from both sites by hand (the Implementer has no network). Confirm decisions 1, 3 and 5.
