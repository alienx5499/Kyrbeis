# Design Document: Hashing Kernel

## Overview

The hashing kernel is the cryptographic foundation of Kyrbeis, implementing SHA-256-based Merkle tree hashing with RFC 8785 canonical JSON serialization. This module provides deterministic, tamper-evident fingerprints for ledger revisions. Every design decision is permanent because changing any hashing rule invalidates all historical digests and Bitcoin anchors.

The kernel is implemented as a pure Rust library (`kyrbeis-hash`) with no I/O, no async code, and no external network calls. A parallel TypeScript implementation must produce byte-identical output for cross-platform verification.

### Design Principles

1. **Determinism**: Identical input data always produces identical hashes, regardless of key order, Unicode representation, or platform
2. **Immutability**: All hashing rules are fixed from the first release; no versioning or migration paths exist
3. **Simplicity**: Pure functions with explicit error handling; no panics in production code
4. **Auditability**: Small, focused modules; no unsafe code; comprehensive test vectors
5. **Cross-platform**: Rust and TypeScript implementations must agree exactly

## Architecture

### Module Structure

The crate is organized into five modules, each with a single responsibility:

```
kyrbeis-hash/
├── src/
│   ├── lib.rs          # Public API exports and module declarations
│   ├── error.rs        # Error types for all failure modes
│   ├── preimage.rs     # Input types and validation logic
│   ├── canonical.rs    # RFC 8785 canonical JSON serialization
│   └── hashes.rs       # SHA-256 hash functions (leaf, node, empty root)
└── tests/
    ├── vectors.rs      # Test vector validation from vectors.json
    ├── rules.rs        # Error case and edge case testing
    └── properties.rs   # Property-based tests with proptest
```

**Rationale for separation:**
- `error.rs`: Centralized error definitions simplify error handling and maintenance
- `preimage.rs`: Input validation is complex (UUID format, op/data constraints) and deserves isolation
- `canonical.rs`: Canonical JSON has intricate rules (NFC normalization, UTF-16 sorting, escape sequences) that must be testable independently
- `hashes.rs`: Hash functions are simple but critical; separating them makes the cryptographic operations explicit
- `lib.rs`: Acts solely as the public interface, hiding implementation details

### Module Dependencies

```
lib.rs
  ├─> error.rs (no dependencies)
  ├─> preimage.rs ──> error.rs
  ├─> canonical.rs ──> error.rs
  └─> hashes.rs (no dependencies)
```

Modules form a shallow dependency tree with no cycles. `hashes.rs` is completely independent of input validation, allowing hash functions to be tested with arbitrary byte arrays.

## Components and Interfaces

### Public API Surface

The crate exports exactly eight public items:

#### 1. Input Types

```rust
pub struct PreimageInput {
    pub v: u32,                    // Schema version, always 1
    pub ledger: String,            // Ledger name
    pub seq: u64,                  // Journal sequence number
    pub block_height: u64,         // Block height
    pub table: String,             // Table name
    pub document_id: String,       // UUID in lowercase hyphenated form
    pub version: u64,              // Document version number
    pub op: Op,                    // Operation type
    pub meta: Meta,                // Metadata
    pub data: Option<serde_json::Value>, // Payload (null for Delete)
}

pub enum Op {
    #[serde(rename = "put")]
    Put,
    #[serde(rename = "delete")]
    Delete,
}

pub struct Meta {
    pub actor: String,             // Who performed the operation
    pub reason: Option<String>,    // Optional explanation
    pub at: String,                // ISO 8601 timestamp
}
```

#### 2. Error Type

```rust
pub enum HashError {
    FloatNotAllowed,
    IntegerOutOfRange,
    InvalidDocumentId,
    DataOnDelete,
    MissingDataOnPut,
    DuplicateKeyAfterNormalization,
}
```

#### 3. Functions

```rust
// Serialize preimage to canonical JSON bytes
pub fn canonical_preimage(input: &PreimageInput) -> Result<Vec<u8>, HashError>;

// Compute leaf hash: SHA-256(0x00 || canonical_bytes)
pub fn leaf_hash(canonical_bytes: &[u8]) -> [u8; 32];

// Compute node hash: SHA-256(0x01 || left || right)
pub fn node_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32];

// Compute empty root: SHA-256(empty string)
pub fn empty_root() -> [u8; 32];
```

### Canonical JSON Serialization

This is the most complex component, implementing RFC 8785 with several critical details.

#### Algorithm Overview

```
canonical_preimage(input):
  1. Validate input structure
     - Check document_id is valid UUID in lowercase hyphenated form
     - Check op/data consistency (no data on Delete, data required on Put)
  
  2. Recursively process all JSON values
     - Normalize all strings to NFC
     - Validate no floats exist
     - Validate integers are in safe range: (-2^53, 2^53)
     - Check for duplicate keys after normalization
  
  3. Serialize to canonical JSON
     - Sort object keys by UTF-16 code unit values
     - Escape control characters and special characters
     - Output with no whitespace
  
  4. Return UTF-8 bytes of canonical string
```

#### UTF-16 Key Sorting: Critical Implementation Detail

**Why UTF-16 and not UTF-8?**

RFC 8785 specifies that JSON object keys must be sorted by **UTF-16 code unit values**, not UTF-8 byte values. This matters for characters outside the Basic Multilingual Plane (BMP).

**Example demonstrating the difference:**

Consider two characters:
- **U+E000** (private use character): 
  - UTF-8: 3 bytes `[0xEE, 0x80, 0x80]`
  - UTF-16: 1 code unit `[0xE000]`
  
- **U+1F600** (😀 grinning face emoji):
  - UTF-8: 4 bytes `[0xF0, 0x9F, 0x98, 0x80]`
  - UTF-16: 2 code units (surrogate pair) `[0xD83D, 0xDE00]`

**Sorting order comparison:**
- **UTF-8 byte order**: U+E000 comes FIRST (0xEE < 0xF0)
- **UTF-16 code unit order**: U+1F600 comes FIRST (0xD83D < 0xE000)

RFC 8785 requires UTF-16 order, which places the emoji (U+1F600) *before* the private use character (U+E000).

**Implementation strategy for Rust:**

```rust
// Convert string to UTF-16 code units, then compare
let key1_utf16: Vec<u16> = key1.encode_utf16().collect();
let key2_utf16: Vec<u16> = key2.encode_utf16().collect();
key1_utf16.cmp(&key2_utf16)
```

This is necessary because Rust strings are internally UTF-8, but RFC 8785 mandates UTF-16 comparison semantics.

**Rationale from RFC 8785:**
> The rationale for basing the sorting algorithm on UTF-16 code units is that it maps directly to the string type in ECMAScript (featured in web browsers and Node.js), Java, and .NET.

Since the TypeScript implementation will use JavaScript's native string comparison (which operates on UTF-16), the Rust implementation must convert to UTF-16 to match.

#### String Escape Rules

Control characters and special characters must be escaped:

| Character | Escape Sequence | Notes |
|-----------|----------------|-------|
| `"`       | `\"`           | Always escaped |
| `\`       | `\\`           | Always escaped |
| U+0008    | `\b`           | Backspace |
| U+000C    | `\f`           | Form feed |
| U+000A    | `\n`           | Line feed |
| U+000D    | `\r`           | Carriage return |
| U+0009    | `\t`           | Tab |
| U+0000 - U+001F (others) | `\uXXXX` | Lowercase hex |

All other Unicode characters (including emojis, accented letters, etc.) are output as-is in UTF-8, not escaped.

#### NFC Normalization

All strings undergo Unicode Normalization Form C (NFC) before serialization:
- Combining characters become precomposed forms where possible
- Example: `"cafe\u0301"` (café as 'cafe' + combining acute accent) → `"café"` (U+00E9)

This ensures that logically identical strings produce identical hashes regardless of their original encoding.

#### Number Constraints

- **No floating point**: Any `f32` or `f64` values result in `FloatNotAllowed` error
- **Safe integer range**: Integers must satisfy `|n| < 2^53 = 9007199254740992`
  - This is the JavaScript safe integer limit
  - Larger integers lose precision in JavaScript and must be rejected
- **Money representation**: Currency amounts are strings of integer paisa (1/100 rupee)
  - Example: Rs 1,18,000.00 → `"11800000"` (decimal string, not number)
  - Tax rates are integer basis points: 9% → `900` (integer, not 0.09)

### Hash Functions

#### Leaf Hash

Computes the hash of a single revision:

```
leaf_hash(canonical_bytes):
  1. Prepend 0x00 byte to canonical_bytes
  2. Apply SHA-256 to the result
  3. Return 32-byte hash
```

**Domain separation**: The `0x00` prefix ensures leaf hashes are distinct from node hashes, preventing second preimage attacks.

#### Node Hash

Combines two child hashes in a Merkle tree:

```
node_hash(left, right):
  1. Concatenate 0x01 || left || right
  2. Apply SHA-256 to the result
  3. Return 32-byte hash
```

**Domain separation**: The `0x01` prefix ensures node hashes are distinct from leaf hashes.

#### Empty Root

The hash of an empty ledger (zero revisions):

```
empty_root():
  1. Apply SHA-256 to empty string
  2. Return 32-byte hash
```

Result: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`

#### Merkle Tree Construction (RFC 6962)

The kernel provides primitive hash functions; the Merkle tree structure itself is implemented in `kyrbeis-ledger`. For reference, the tree follows RFC 6962's algorithm:

- **Empty tree**: `MTH({}) = SHA-256("")`
- **Single leaf**: `MTH({d0}) = SHA-256(0x00 || d0)`
- **Multiple leaves**: `MTH(D[n]) = SHA-256(0x01 || MTH(D[0:k]) || MTH(D[k:n]))`
  where `k` is the largest power of 2 strictly less than `n`

**Example with 7 leaves:**
```
         root
        /    \
      n1      n2
     / \     / \
    n3  n4  n5  leaf6
   / \ / \ / \
  L0 L1 L2 L3 L4 L5
```

Where `k=4` splits `[0:4]` and `[4:7]`.

### Input Validation

Validation occurs in `preimage.rs` before serialization:

#### Document ID Validation

- Must be a valid UUID in **lowercase hyphenated format**: `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`
- Regex pattern: `^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`
- Uppercase letters, missing hyphens, or incorrect segment lengths result in `InvalidDocumentId` error

#### Operation-Data Consistency

- **Delete operations**: `data` field must be `null`
  - If non-null: `DataOnDelete` error
- **Put operations**: `data` field must be non-null
  - If null: `MissingDataOnPut` error

These checks prevent logical inconsistencies that would produce meaningless hashes.

## Error Handling

The crate uses `Result<T, HashError>` for all fallible operations. No panics occur in production code paths (`src/` directory).

### Error Variants

| Error | Cause | Example |
|-------|-------|---------|
| `FloatNotAllowed` | JSON value contains f32/f64 | `{"rate": 18.5}` |
| `IntegerOutOfRange` | Integer ≥ 2^53 or ≤ -2^53 | `{"n": 9007199254740992}` |
| `InvalidDocumentId` | UUID format invalid | `"01920000-0000-7000-8000-00000000000G"` (G invalid) |
| `DataOnDelete` | Delete op has non-null data | `op=Delete, data={"x": 1}` |
| `MissingDataOnPut` | Put op has null data | `op=Put, data=null` |
| `DuplicateKeyAfterNormalization` | Keys collide after NFC | `{"cafe\u0301": 1, "café": 2}` |

### Error Propagation

```rust
// Validation returns Result
pub fn canonical_preimage(input: &PreimageInput) -> Result<Vec<u8>, HashError> {
    validate_document_id(&input.document_id)?;
    validate_op_data_consistency(&input.op, &input.data)?;
    let normalized = normalize_and_validate_json(input)?;
    Ok(serialize_canonical(&normalized))
}
```

Callers handle errors explicitly; no silent failures.

## Data Models

### PreimageInput Structure

The preimage object has exactly 10 fields, serialized in this canonical order:

```json
{
  "v": 1,
  "ledger": "demo",
  "seq": 0,
  "block_height": 0,
  "table": "invoices",
  "document_id": "01920000-0000-7000-8000-000000000001",
  "version": 0,
  "op": "put",
  "meta": {
    "actor": "clerk-1",
    "reason": null,
    "at": "2026-11-01T00:00:00Z"
  },
  "data": {
    "number": "INV-1",
    "total_paisa": "11800000"
  }
}
```

**Field semantics:**
- `v`: Schema version (always 1 in this release)
- `ledger`: Ledger name identifying the ledger instance
- `seq`: Journal sequence number (position in append-only log)
- `block_height`: Block height (grouping for atomic commits)
- `table`: Table name (document category within ledger)
- `document_id`: UUIDv7 in lowercase hyphenated form
- `version`: Document version (0 for first revision, increments on update)
- `op`: Operation type ("put" or "delete")
- `meta`: Metadata object with actor, optional reason, and timestamp
- `data`: Arbitrary JSON payload (must be null for delete, non-null for put)

### Money and Tax Representation

**Currency amounts** (paisa):
- Type: String containing decimal integer
- Rationale: Avoids floating-point imprecision; JavaScript safe
- Example: Rs 5,000,000.00 = `"50000000000"` paisa

**Tax rates** (basis points):
- Type: Integer
- 1 basis point = 0.01%
- Example: 9% CGST = `900` basis points

This design ensures no floating-point errors and cross-platform compatibility.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Canonical JSON is Key-Order Independent

*For any* valid PreimageInput object, reordering object keys at any nesting level SHALL produce identical canonical bytes.
**Validates: Requirements HSH-1.1, HSH-1.2, HSH-7.1**

### Property 2: Canonical JSON is Unicode-Normalization Independent

*For any* string representable in both NFD and NFC forms, canonical_preimage SHALL produce identical output regardless of input normalization.
**Validates: Requirements HSH-1.3, HSH-7.2**

### Property 3: Canonical JSON Contains No Extraneous Whitespace

*For all* valid PreimageInput objects, the canonical bytes SHALL NOT contain space (U+0020) or newline (U+000A) characters outside of string values.
**Validates: Requirements HSH-1.1, HSH-7.3**

### Property 4: Canonical Preimage Never Panics on Valid Input

*For all* valid PreimageInput objects (passing validation), canonical_preimage SHALL return either Ok or Err, never panic.
**Validates: Requirements HSH-7.4, HSH-10.2**

### Property 5: Floats are Rejected

*For any* PreimageInput containing a floating-point number in the data field, canonical_preimage SHALL return FloatNotAllowed error.
**Validates: Requirements HSH-1.8, HSH-8.1**

### Property 6: Integers Outside Safe Range are Rejected

*For any* integer with absolute value ≥ 2^53, canonical_preimage SHALL return IntegerOutOfRange error.
**Validates: Requirements HSH-1.9, HSH-8.2, HSH-8.3, HSH-8.4**

### Property 7: Leaf and Node Hashes Differ for Same Input

*For any* 32-byte input used both as canonical preimage (leaf) and as left hash (node with zero right hash), the resulting hashes SHALL differ.
**Validates: Requirements HSH-8.9**

### Property 8: Delete Operations Reject Non-Null Data

*For any* PreimageInput with op=Delete and data!=null, canonical_preimage SHALL return DataOnDelete error.
**Validates: Requirements HSH-2.4**

### Property 9: Put Operations Require Data

*For any* PreimageInput with op=Put and data=null, canonical_preimage SHALL return MissingDataOnPut error.
**Validates: Requirements HSH-2.5**

### Property 10: Invalid Document IDs are Rejected

*For any* document_id not matching the lowercase UUID format `^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`, canonical_preimage SHALL return InvalidDocumentId error.
**Validates: Requirements HSH-2.2, HSH-2.3, HSH-8.5**

## Testing Strategy

Testing uses a three-layer approach: test vectors for exact byte verification, example-based unit tests for error cases and edge cases, and property-based tests for comprehensive input coverage.

### Test Architecture

#### 1. Test Vectors (`tests/vectors.rs`)

- **Purpose**: Verify exact byte-for-byte output against known-good values
- **Source**: `skeleton/vectors/vectors.json` generated by independent Node.js script
- **Scope**: 
  - 4 leaf hash test cases (single-put, delete, unicode-nfc, money-paisa)
  - 1 node hash test case
  - 1 empty root test case
  - 2 reject test cases (FloatNotAllowed, IntegerOutOfRange)
- **Validation**: 
  - Each test case specifies expected hash (full 64 hex characters)
  - Rust implementation must match exactly
  - TypeScript implementation must also match (verified separately)

**Test case format:**
```json
{
  "leaf_tests": [
    {
      "name": "single-put",
      "preimage": { /* PreimageInput */ },
      "expected_hash": "6c2e50f3..."
    }
  ]
}
```

#### 2. Example-Based Unit Tests (`tests/rules.rs`)

- **Purpose**: Verify error handling and edge cases with concrete examples
- **Coverage**:
  - One test per error variant (6 tests)
  - Edge case: integer at boundary (2^53 - 1 accepted, 2^53 rejected)
  - Edge case: empty data object vs null data
  - Edge case: duplicate keys after normalization
  - UTF-16 sorting examples (emoji vs BMP characters)
  - String escape sequences (control characters, quotes, backslashes)
  - Leaf vs node domain separation (same 32 bytes, different hashes)

**Example:**
```rust
#[test]
fn float_rejected() {
    let input = PreimageInput {
        data: Some(json!({"rate": 18.5})),
        // ... other fields
    };
    assert!(matches!(
        canonical_preimage(&input),
        Err(HashError::FloatNotAllowed)
    ));
}
```

#### 3. Property-Based Tests (`tests/properties.rs`)

- **Purpose**: Verify correctness properties across randomly generated inputs
- **Library**: `proptest` crate
- **Configuration**: Minimum 256 test cases per property
- **Regression tracking**: Failed seeds saved in `tests/regressions/`

**Property test structure:**
```rust
// Feature: hashing-kernel, Property 1: Canonical JSON is Key-Order Independent
proptest! {
    #[test]
    fn key_order_independence(input in arb_preimage_input()) {
        let canonical1 = canonical_preimage(&input)?;
        let shuffled = shuffle_all_keys(&input);
        let canonical2 = canonical_preimage(&shuffled)?;
        prop_assert_eq!(canonical1, canonical2);
    }
}
```

**Property test generators:**
- `arb_preimage_input()`: Generates valid PreimageInput with random data
- `arb_unicode_string()`: Generates strings with NFD/NFC variations
- `arb_safe_integer()`: Generates integers in range `(-2^53, 2^53)`
- `arb_json_value()`: Generates arbitrary JSON without floats

Each property test includes a comment referencing its design property and requirement IDs.

### Test Vector Generation

The vector generator is a critical component ensuring Rust and TypeScript implementations agree.

**Design constraints:**
- **Independence**: Must NOT import or call Rust code
- **Determinism**: Two runs without code changes produce byte-identical output
- **Built-in only**: Uses only Node.js built-in modules (`crypto`, `fs`, no npm packages)
- **Idempotence**: Running `node skeleton/vectors/generate.mjs` twice produces no git diff

**Implementation approach:**
```javascript
// skeleton/vectors/generate.mjs
import crypto from 'crypto';
import fs from 'fs';

function canonicalJson(obj) {
  // Implement RFC 8785 in JavaScript
  // - NFC normalize all strings
  // - Sort keys by native JS comparison (UTF-16)
  // - Escape control characters
  return JSON.stringify(obj, replacer, 0); // No whitespace
}

function leafHash(preimageBytes) {
  const prefixed = Buffer.concat([Buffer.from([0x00]), preimageBytes]);
  return crypto.createHash('sha256').update(prefixed).digest('hex');
}

// Generate all test cases
const vectors = {
  leaf_tests: [ /* ... */ ],
  node_tests: [ /* ... */ ],
  empty_root: leafHash(Buffer.from('')),
  reject_tests: [ /* ... */ ]
};

fs.writeFileSync('skeleton/vectors/vectors.json', JSON.stringify(vectors, null, 2));
```

The generator serves as an independent reference implementation. If Rust and JavaScript implementations both pass the vectors, they are guaranteed to agree.

### Continuous Integration

CI runs four verification steps:

```bash
# 1. Format check
cargo fmt --check

# 2. Lint check (deny warnings)
cargo clippy --workspace --all-targets -- -D warnings

# 3. Test all crates
cargo test --workspace

# 4. Vector idempotence check
node skeleton/vectors/generate.mjs
git diff --exit-code skeleton/vectors/vectors.json
```

All steps must pass before merge.

## Data Flow

The typical flow for hashing a revision:

```
1. Application constructs PreimageInput
   ↓
2. Call canonical_preimage(input)
   ↓
3. Validate document_id format
   ↓
4. Validate op/data consistency
   ↓
5. Recursively process JSON:
   - Normalize strings to NFC
   - Check for floats → FloatNotAllowed
   - Check integer range → IntegerOutOfRange
   - Check duplicate keys → DuplicateKeyAfterNormalization
   ↓
6. Sort all object keys by UTF-16 code units
   ↓
7. Serialize to JSON with escape sequences
   ↓
8. Convert to UTF-8 bytes
   ↓
9. Return Result<Vec<u8>, HashError>
   ↓
10. Call leaf_hash(canonical_bytes)
   ↓
11. Prepend 0x00, compute SHA-256
   ↓
12. Return [u8; 32] leaf hash
```

Node hashes are computed later by the Merkle tree builder in `kyrbeis-ledger`, using `node_hash(left, right)`.

## Dependencies

All dependencies are explicitly listed in `Cargo.toml`:

### Production Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `sha2` | 0.10 | SHA-256 hashing (FIPS 180-4 compliant) |
| `unicode-normalization` | 0.1 | NFC normalization (Unicode Standard) |
| `uuid` | 1.0 | UUID validation and parsing |
| `serde` | 1.0 | Serialization traits (with `derive` feature) |
| `serde_json` | 1.0 | JSON serialization and Value type |

### Development Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `proptest` | 1.0 | Property-based testing framework |
| `hex` | 0.4 | Hex encoding for test output |

No dependencies on async runtimes, HTTP clients, or database drivers. The kernel is purely computational.

## Constraints and Non-Functional Requirements

### Safety and Correctness

1. **No unsafe code**: Entire crate is safe Rust; no `unsafe` blocks
2. **No unwrap/expect**: All `unwrap()` and `expect()` calls are forbidden in `src/` directory (tests may use them)
3. **No floating point**: No use of `f32` or `f64` types anywhere in the codebase
4. **No panics**: All error paths return `Result` or `Option`; production code never panics

### Purity Constraints

1. **No I/O operations**: No file system, network, or environment variable access
2. **No async code**: No `async`/`await`, no `tokio`, no futures
3. **No global mutable state**: No `static mut`, no `OnceCell`, no `lazy_static`
4. **Deterministic**: Same input always produces same output (no randomness, no timestamps)

### Code Quality

1. **File size limit**: Every file must be ≤ 300 lines (including comments and blank lines)
2. **Module boundaries**: Each module exports only necessary items; implementation details stay private
3. **Dependency on traits**: Where possible, depend on traits rather than concrete types
4. **Single responsibility**: Each module, struct, and function does one thing

### Performance Considerations

While correctness is paramount, performance is acceptable:
- SHA-256 is hardware-accelerated on modern CPUs
- Canonical JSON serialization is O(n log n) due to key sorting
- Memory allocation is bounded by input size
- No unnecessary clones; use borrows where possible

No benchmarking is required unless performance becomes a bottleneck (it won't for realistic ledger sizes).

## Migration and Versioning

**There is no migration strategy.** The hashing rules are frozen forever. If a change is needed:

1. Create a new crate (`kyrbeis-hash-v2`)
2. Start a new ledger with the new hashing rules
3. Leave existing ledgers using `kyrbeis-hash` v1

Changing any rule invalidates all historical digests and Bitcoin anchors, making tampering undetectable. Therefore, the `v` field in PreimageInput is always `1` and will never change.

## Cross-Platform Verification

The TypeScript implementation lives in `skeleton/packages/hash/` and must:

1. Use only built-in Node.js APIs (no npm dependencies beyond TypeScript itself)
2. Implement identical validation rules
3. Use JavaScript's native string comparison (which is UTF-16 based)
4. Pass the same `vectors.json` test suite

**Key implementation notes for TypeScript:**
- JavaScript strings are UTF-16: no conversion needed for key sorting
- Use `String.prototype.normalize('NFC')` for normalization
- Use `crypto.createHash('sha256')` for hashing
- Use `JSON.stringify()` with custom replacer for canonical JSON

Both implementations are tested against the same ground truth (vectors.json), ensuring agreement.

## Security Considerations

### Cryptographic Properties

- **Collision resistance**: SHA-256 provides ~128-bit security against collisions
- **Second preimage resistance**: Domain separation (0x00 for leaves, 0x01 for nodes) prevents attacks where an attacker finds a different preimage hashing to the same value
- **Merkle tree security**: RFC 6962 construction provides tamper evidence; changing any leaf requires changing the root

### Input Validation

- **UUID format enforcement**: Prevents injection of non-UUID strings that might bypass downstream validation
- **Integer range enforcement**: Prevents JavaScript precision loss and overflow bugs
- **Op/data consistency**: Prevents logical errors in ledger operations

### No Side Channels

The implementation makes no attempt to be constant-time. Side-channel resistance is not a goal because:
- Preimage data is not secret (ledger revisions are stored in plaintext)
- Hash inputs and outputs are public
- The threat model assumes adversaries can read all data; tampering detection is the goal, not confidentiality

## Open Questions and Future Considerations

None. The design is complete and frozen.

Any perceived improvements must be implemented in a separate crate with a new version number, starting a new lineage of ledgers.

## Appendix: Test Vector Examples

### Example 1: single-put

**Preimage:**
```json
{
  "v": 1,
  "ledger": "demo",
  "seq": 0,
  "block_height": 0,
  "table": "invoices",
  "document_id": "01920000-0000-7000-8000-000000000001",
  "version": 0,
  "op": "put",
  "meta": {
    "actor": "clerk-1",
    "reason": null,
    "at": "2026-11-01T00:00:00Z"
  },
  "data": {
    "number": "INV-1",
    "total_paisa": "11800000"
  }
}
```

**Expected canonical bytes (truncated):**
```
{"at":"2026-11-01T00:00:00Z","actor":"clerk-1","block_height":0,...
```

**Expected leaf hash (hex):**
```
6c2e50f3a47a8b49e2f95f9e5c8b3f7d...
```

### Example 2: unicode-nfc

**Preimage:**
```json
{
  "data": {
    "note": "cafe\u0301"
  }
}
```

**Normalized (NFC):**
```json
{
  "data": {
    "note": "café"
  }
}
```

Both inputs produce identical hashes because `cafe\u0301` (NFD) and `café` (NFC) normalize to the same form.

### Example 3: UTF-16 Sorting

**Input object:**
```json
{
  "\u20ac": "Euro Sign",
  "\r": "Carriage Return",
  "\ud83d\ude00": "Emoji: Grinning Face",
  "\u00f6": "Latin Small Letter O With Diaeresis"
}
```

**Canonical key order (by UTF-16 code units):**
```
1. "\r" (U+000D → 0x000D)
2. "\u00f6" (U+00F6 → 0x00F6)
3. "\u20ac" (U+20AC → 0x20AC)
4. "\ud83d\ude00" (U+1F600 → 0xD83D, 0xDE00)
```

This demonstrates that multi-unit characters (emoji) sort by their first code unit.
