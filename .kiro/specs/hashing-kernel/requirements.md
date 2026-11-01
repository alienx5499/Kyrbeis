# Requirements Document

## Introduction

The hashing kernel is the foundational cryptographic module for Kyrbeis, a tamper-evident ledger system. This module implements SHA-256-based Merkle tree hashing with RFC 8785 canonical JSON serialization. Every rule is fixed from the first revision because changing any rule invalidates all digests and anchors ever made. A TypeScript implementation must produce identical bytes, requiring precise adherence to all specifications.

## Glossary

- **Hashing_Kernel**: The foundational cryptographic module that produces SHA-256 hashes of ledger revisions
- **Preimage**: The canonical JSON representation of a revision that is hashed to produce a leaf hash
- **Leaf_Hash**: SHA-256(0x00 || canonical_preimage_bytes) for a single revision
- **Node_Hash**: SHA-256(0x01 || left_hash || right_hash) for combining two hashes in a Merkle tree
- **Empty_Root**: SHA-256 of the empty string, representing a tree with zero revisions
- **Canonical_JSON**: RFC 8785 compliant JSON with no whitespace, sorted keys by UTF-16 code units, and NFC-normalized strings
- **NFC_Normalization**: Unicode Normalization Form Canonical Composed, where combining characters become precomposed forms
- **Paisa**: The smallest currency unit (1/100 rupee), represented as a decimal string
- **Basis_Point**: 1/10000 of a percentage point, represented as an integer
- **Vector_Generator**: Independent Node.js script that produces test vectors without calling Rust code

## Requirements

### HSH-1: Canonical JSON Serialization

**User Story:** As a ledger operator, I want preimage data serialized to canonical JSON, so that identical data always produces identical hashes regardless of key order or Unicode representation.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL serialize preimage objects to RFC 8785 canonical JSON with no whitespace
2. THE Hashing_Kernel SHALL sort object keys by UTF-16 code unit values before serialization
3. THE Hashing_Kernel SHALL apply NFC normalization to all strings before serialization
4. THE Hashing_Kernel SHALL escape double quotes, backslashes, and control characters in strings
5. THE Hashing_Kernel SHALL use short escape sequences (\b, \f, \n, \r, \t) for common control characters
6. THE Hashing_Kernel SHALL use \uXXXX format with lowercase hexadecimal for other control characters
7. THE Hashing_Kernel SHALL serialize integers in decimal notation
8. IF a JSON value contains a floating-point number, THEN THE Hashing_Kernel SHALL return FloatNotAllowed error
9. IF an integer has absolute value greater than or equal to 2^53, THEN THE Hashing_Kernel SHALL return IntegerOutOfRange error
10. WHEN two object keys become identical after NFC normalization, THE Hashing_Kernel SHALL return DuplicateKeyAfterNormalization error

### HSH-2: Preimage Structure and Validation

**User Story:** As a ledger operator, I want preimage inputs validated, so that only well-formed revisions can be hashed.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL accept PreimageInput with fields: v, ledger, seq, block_height, table, document_id, version, op, meta, data
2. THE Hashing_Kernel SHALL validate document_id as a UUID in lowercase hyphenated form (8-4-4-4-12 pattern)
3. IF document_id is not a valid lowercase UUID format, THEN THE Hashing_Kernel SHALL return InvalidDocumentId error
4. WHEN op is Delete and data is not null, THE Hashing_Kernel SHALL return DataOnDelete error
5. WHEN op is Put and data is null, THE Hashing_Kernel SHALL return MissingDataOnPut error
6. THE Hashing_Kernel SHALL accept Meta with fields: actor, reason (optional), at (ISO 8601 timestamp string)
7. THE Hashing_Kernel SHALL accept Op as either Put or Delete, serialized as lowercase strings

### HSH-3: Leaf Hash Computation

**User Story:** As a ledger operator, I want revisions hashed as leaves, so that each revision has a unique cryptographic fingerprint.

#### Acceptance Criteria

1. WHEN computing a leaf hash, THE Hashing_Kernel SHALL prepend 0x00 byte to canonical preimage bytes
2. WHEN computing a leaf hash, THE Hashing_Kernel SHALL apply SHA-256 to the prefixed bytes
3. THE Hashing_Kernel SHALL return a 32-byte hash as the leaf hash output
4. WHEN given test case single-put (seq=0, height=0, version=0, op=put, ledger="demo", table="invoices", document_id="01920000-0000-7000-8000-000000000001", actor="clerk-1", reason=null, at="2026-11-01T00:00:00Z", data={number:"INV-1", total_paisa:"11800000"}), THE Hashing_Kernel SHALL produce a hash starting with 6c2e50f3
5. WHEN given test case delete (seq=1, height=1, version=1, op=delete, ledger="demo", table="invoices", document_id="01920000-0000-7000-8000-000000000001", actor="clerk-1", reason="duplicate entry", at="2026-11-01T00:05:00Z", data=null), THE Hashing_Kernel SHALL produce a hash starting with 4555a266
6. WHEN given test case unicode-nfc (seq=2, height=2, version=0, op=put, ledger="demo", table="invoices", document_id="01920000-0000-7000-8000-000000000001", actor="clerk-2", reason=null, at="2026-11-01T00:10:00Z", data={note:"cafe\u0301"}), THE Hashing_Kernel SHALL produce a hash starting with eec918c0
7. WHEN given test case money-paisa (seq=3, height=3, version=0, op=put, ledger="demo", table="invoices", document_id="01920000-0000-7000-8000-000000000001", actor="clerk-1", reason=null, at="2026-11-01T00:15:00Z", data={total_paisa:"50000000000", cgst_bp:900, sgst_bp:900}), THE Hashing_Kernel SHALL produce a hash starting with 08442ae9

### HSH-4: Node Hash Computation

**User Story:** As a ledger operator, I want node hashes computed from child hashes, so that Merkle trees can be constructed.

#### Acceptance Criteria

1. WHEN combining two child hashes, THE Hashing_Kernel SHALL prepend 0x01 byte to the concatenated hashes
2. WHEN combining two child hashes, THE Hashing_Kernel SHALL concatenate left hash followed by right hash
3. WHEN combining two child hashes, THE Hashing_Kernel SHALL apply SHA-256 to the prefixed concatenation
4. THE Hashing_Kernel SHALL return a 32-byte hash as the node hash output
5. WHEN given the leaf hashes from single-put and delete test cases, THE Hashing_Kernel SHALL produce a node hash starting with 58b0392b

### HSH-5: Empty Tree Root

**User Story:** As a ledger operator, I want the empty tree root hash defined, so that ledgers with zero revisions have a consistent starting state.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL compute the empty root as SHA-256 of the empty string
2. THE Hashing_Kernel SHALL produce an empty root hash starting with e3b0c442

### HSH-6: Test Vector Generation and Validation

**User Story:** As a cross-platform developer, I want independent test vectors, so that Rust and TypeScript implementations can be verified against the same ground truth.

#### Acceptance Criteria

1. THE Vector_Generator SHALL be implemented in Node.js using only built-in modules
2. THE Vector_Generator SHALL produce vectors.json in a deterministic, idempotent manner
3. WHEN the Vector_Generator runs twice without code changes, THE output SHALL be byte-identical
4. THE Vector_Generator SHALL include all four leaf test cases with expected hash prefixes
5. THE Vector_Generator SHALL include the node hash test case
6. THE Vector_Generator SHALL include the empty root test case
7. THE Vector_Generator SHALL include reject test cases for FloatNotAllowed and IntegerOutOfRange
8. THE Hashing_Kernel SHALL pass all test vectors in tests/vectors.rs

### HSH-7: Canonical JSON Properties

**User Story:** As a ledger operator, I want canonical JSON properties verified, so that serialization edge cases are tested comprehensively.

#### Acceptance Criteria

1. FOR ALL valid PreimageInput objects with keys in any order, THE Hashing_Kernel SHALL produce identical canonical bytes
2. FOR ALL strings representable in both NFD and NFC forms, THE Hashing_Kernel SHALL produce identical canonical output
3. FOR ALL canonical JSON output, THE output SHALL NOT contain space or newline characters outside string values
4. FOR ALL valid PreimageInput objects, THE canonical_preimage function SHALL NOT panic

### HSH-8: Error Case Validation

**User Story:** As a ledger operator, I want error cases tested, so that invalid inputs are reliably rejected.

#### Acceptance Criteria

1. WHEN given {rate:18.5}, THE Hashing_Kernel SHALL return FloatNotAllowed error
2. WHEN given {n:9007199254740992}, THE Hashing_Kernel SHALL return IntegerOutOfRange error
3. WHEN given {n:-9007199254740992}, THE Hashing_Kernel SHALL return IntegerOutOfRange error
4. WHEN given {n:9007199254740991}, THE Hashing_Kernel SHALL accept the value
5. WHEN given document_id with uppercase characters, THE Hashing_Kernel SHALL return InvalidDocumentId error
6. WHEN given object keys that collide after normalization, THE Hashing_Kernel SHALL return DuplicateKeyAfterNormalization error
7. THE Hashing_Kernel SHALL demonstrate correct UTF-16 key sorting in tests
8. THE Hashing_Kernel SHALL demonstrate all string escape rules in tests
9. THE Hashing_Kernel SHALL demonstrate that leaf and node hashes produce different outputs for the same 32-byte input

### HSH-9: Workspace and Module Structure

**User Story:** As a Rust developer, I want the workspace structured correctly, so that the crate builds cleanly and follows project conventions.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL reside in a Cargo workspace at repository root
2. THE workspace Cargo.toml SHALL use edition 2024 and resolver version 3
3. THE workspace SHALL include all folders under skeleton/crates as members
4. THE kyrbeis-hash crate SHALL reside in skeleton/crates/kyrbeis-hash
5. THE kyrbeis-hash crate SHALL depend on sha2, serde with derive feature, serde_json, unicode-normalization, and uuid for production
6. THE kyrbeis-hash crate SHALL depend on hex and proptest for development
7. THE kyrbeis-hash crate SHALL contain src/lib.rs for module declarations and re-exports
8. THE kyrbeis-hash crate SHALL contain src/preimage.rs for input types and validation
9. THE kyrbeis-hash crate SHALL contain src/canonical.rs for canonical JSON serialization
10. THE kyrbeis-hash crate SHALL contain src/hashes.rs for hash functions
11. THE kyrbeis-hash crate SHALL contain src/error.rs for error types
12. THE kyrbeis-hash crate SHALL contain tests/vectors.rs for vector validation
13. THE kyrbeis-hash crate SHALL contain tests/rules.rs for error case testing
14. THE kyrbeis-hash crate SHALL contain tests/properties.rs for property-based tests
15. THE repository SHALL contain skeleton/vectors/generate.mjs for vector generation
16. THE repository SHALL contain skeleton/vectors/vectors.json produced by the generator
17. THE repository SHALL contain README.md at root describing Kyrbeis as tamper-evident ledger built with Kiro for Kiroween 2026

### HSH-10: Code Quality and Safety Constraints

**User Story:** As a security-conscious developer, I want the code free of unsafe operations, so that the hashing kernel is auditable and reliable.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL NOT use unsafe code blocks
2. THE Hashing_Kernel SHALL NOT call unwrap or expect in production code paths
3. THE Hashing_Kernel SHALL NOT use f32 or f64 types anywhere
4. THE Hashing_Kernel SHALL NOT perform IO operations
5. THE Hashing_Kernel SHALL NOT use async code
6. THE Hashing_Kernel SHALL NOT maintain global mutable state
7. THE Hashing_Kernel SHALL contain no file exceeding 300 lines

### HSH-11: Build and Test Commands

**User Story:** As a continuous integration system, I want standard commands for verification, so that code quality is enforced automatically.

#### Acceptance Criteria

1. WHEN running `cargo fmt --check`, THE command SHALL report no formatting issues
2. WHEN running `cargo clippy --workspace --all-targets -- -D warnings`, THE command SHALL report no warnings or errors
3. WHEN running `cargo test --workspace`, THE command SHALL pass all tests
4. WHEN running `node skeleton/vectors/generate.mjs` twice, THE second run SHALL produce no file changes

### HSH-12: Property-Based Testing

**User Story:** As a test engineer, I want property-based tests with regression tracking, so that discovered edge cases remain tested.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL run property tests with at least 256 test cases per property
2. WHEN a property test finds a counterexample, THE seed SHALL be saved in tests/regressions/
3. THE property tests SHALL include comments naming the requirement ID they prove (e.g., "// proves HSH-1")
4. THE property tests SHALL verify that identical data with different key orders produces identical canonical bytes
5. THE property tests SHALL verify that strings in NFD vs NFC forms produce identical leaf hashes
6. THE property tests SHALL verify that canonical output never contains whitespace outside strings
7. THE property tests SHALL verify that canonical_preimage never panics on valid inputs

### HSH-13: Public API Surface

**User Story:** As a library consumer, I want a well-defined public API, so that I can integrate the hashing kernel into other components.

#### Acceptance Criteria

1. THE Hashing_Kernel SHALL export PreimageInput struct with public fields: v, ledger, seq, block_height, table, document_id, version, op, meta, data
2. THE Hashing_Kernel SHALL export Op enum with variants: Put, Delete
3. THE Hashing_Kernel SHALL export Meta struct with public fields: actor, reason, at
4. THE Hashing_Kernel SHALL export HashError enum with variants: FloatNotAllowed, IntegerOutOfRange, InvalidDocumentId, DataOnDelete, MissingDataOnPut, DuplicateKeyAfterNormalization
5. THE Hashing_Kernel SHALL export canonical_preimage function returning Result<Vec<u8>, HashError>
6. THE Hashing_Kernel SHALL export leaf_hash function accepting preimage bytes and returning 32-byte array
7. THE Hashing_Kernel SHALL export node_hash function accepting two 32-byte arrays and returning 32-byte array
8. THE Hashing_Kernel SHALL export empty_root function returning 32-byte array
