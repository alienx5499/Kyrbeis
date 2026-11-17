# Implementation Plan: Hashing Kernel

## Overview

Implement the cryptographic foundation of Kyrbeis: a pure Rust library for SHA-256-based Merkle tree hashing with RFC 8785 canonical JSON serialization. This implementation follows strict TDD principles—write failing tests first, then implement to make them pass. The design is frozen forever because changing any hashing rule invalidates all historical digests and Bitcoin anchors.

## Tasks

- [x] 1. Set up Cargo workspace and crate structure
  - Create workspace Cargo.toml at repository root with edition 2024, resolver version 3
  - Create skeleton/crates/kyrbeis-hash/ directory structure
  - Create kyrbeis-hash Cargo.toml with all dependencies (sha2, serde with derive feature, serde_json, unicode-normalization, uuid for production; hex, proptest for dev)
  - Create skeleton/crates/kyrbeis-hash/src/ and skeleton/crates/kyrbeis-hash/tests/ directories
  - Verify `cargo build` succeeds on empty crate
  - _Requirements: HSH-9.1, HSH-9.2, HSH-9.3, HSH-9.4, HSH-9.5, HSH-9.6_

- [x] 2. Implement error types and basic preimage structure
  - [x] 2.1 Create error.rs with HashError enum
    - Define all six error variants: FloatNotAllowed, IntegerOutOfRange, InvalidDocumentId, DataOnDelete, MissingDataOnPut, DuplicateKeyAfterNormalization
    - Implement Display and Error traits
    - Add documentation comments for each variant
    - _Requirements: HSH-13.4, HSH-8.1, HSH-8.2, HSH-8.5, HSH-2.3, HSH-2.4, HSH-2.5_
  
  - [x] 2.2 Create preimage.rs with input types
    - Define PreimageInput struct with all 10 fields (v, ledger, seq, block_height, table, document_id, version, op, meta, data)
    - Define Op enum with Put and Delete variants, serde rename to lowercase
    - Define Meta struct with actor, reason (Option<String>), at fields
    - Add Serialize, Deserialize derives to all types
    - _Requirements: HSH-13.1, HSH-13.2, HSH-13.3, HSH-2.1, HSH-2.6, HSH-2.7_
  
  - [x] 2.3 Create lib.rs with module declarations
    - Declare and re-export all public types and functions
    - Add crate-level documentation
    - _Requirements: HSH-9.7, HSH-13.1, HSH-13.2, HSH-13.3, HSH-13.4_

- [x] 3. Write test vector infrastructure (tests will fail initially)
  - [x] 3.1 Create tests/vectors.rs
    - Write test functions that load skeleton/vectors/vectors.json
    - Parse JSON and extract test cases (4 leaf tests, 1 node test, 1 empty root, 2 reject tests)
    - Write assertions comparing computed hashes with expected hashes from vectors.json
    - Tests will fail because vectors.json doesn't exist yet and functions aren't implemented
    - _Requirements: HSH-6.1, HSH-6.4, HSH-6.5, HSH-6.6, HSH-6.7, HSH-6.8, HSH-3.4, HSH-3.5, HSH-3.6, HSH-3.7, HSH-4.5, HSH-5.2_
  
  - [x] 3.2 Write property test for canonical JSON key order independence
    - **Property 1: Canonical JSON is Key-Order Independent**
    - **Validates: Requirements HSH-1.1, HSH-1.2, HSH-7.1**

- [x] 4. Generate test vectors with independent Node.js script
  - Create skeleton/vectors/generate.mjs using only Node.js built-in modules (crypto, fs)
  - Implement RFC 8785 canonical JSON in JavaScript (NFC normalization, UTF-16 key sorting, escape sequences, no whitespace)
  - Implement leaf_hash, node_hash, empty_root functions in JavaScript
  - Generate vectors.json with all test cases: single-put (6c2e50f3), delete (4555a266), unicode-nfc (eec918c0), money-paisa (08442ae9), node hash (58b0392b), empty root (e3b0c442)
  - Include reject test cases for float and integer out of range
  - Verify idempotence: run script twice, check git diff shows no changes
  - _Requirements: HSH-6.1, HSH-6.2, HSH-6.3, HSH-6.4, HSH-6.5, HSH-6.6, HSH-6.7, HSH-11.4_

- [x] 5. Checkpoint - Verify test vector generation
  - Ensure all tests pass, ask the user if questions arise.

- [x] 6. Implement preimage validation
  - [x] 6.1 Add document_id validation to preimage.rs
    - Implement regex check for lowercase UUID format: ^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$
    - Return InvalidDocumentId error for non-matching format
    - Use uuid crate for validation, not regex parsing
    - _Requirements: HSH-2.2, HSH-2.3_
  
  - [x] 6.2 Add op/data consistency validation
    - Check op=Delete requires data=None, return DataOnDelete error if violated
    - Check op=Put requires data=Some(_), return MissingDataOnPut error if violated
    - _Requirements: HSH-2.4, HSH-2.5_
  
  - [x] 6.3 Write property test for delete operations reject non-null data
    - **Property 8: Delete Operations Reject Non-Null Data**
    - **Validates: Requirements HSH-2.4**
  
  - [x] 6.4 Write property test for put operations require data
    - **Property 9: Put Operations Require Data**
    - **Validates: Requirements HSH-2.5**
  
  - [x] 6.5 Write property test for invalid document IDs are rejected
    - **Property 10: Invalid Document IDs are Rejected**
    - **Validates: Requirements HSH-2.2, HSH-2.3, HSH-8.5**

- [x] 7. Implement canonical JSON serialization
  - [x] 7.1 Create canonical.rs with JSON normalization and validation
    - Implement recursive JSON value processing: NFC normalization for all strings, float detection (return FloatNotAllowed), integer range check (return IntegerOutOfRange for |n| >= 2^53)
    - Implement duplicate key detection after normalization (return DuplicateKeyAfterNormalization)
    - Implement UTF-16 key sorting: convert keys to Vec<u16> via encode_utf16(), compare as per RFC 8785
    - Implement string escape rules: \", \\, \b, \f, \n, \r, \t for special chars, \uXXXX (lowercase hex) for other control chars
    - Implement canonical_preimage function that validates input, normalizes JSON, sorts keys, serializes without whitespace, returns UTF-8 bytes
    - _Requirements: HSH-1.1, HSH-1.2, HSH-1.3, HSH-1.4, HSH-1.5, HSH-1.6, HSH-1.7, HSH-1.8, HSH-1.9, HSH-1.10, HSH-13.5_
  
  - [x] 7.2 Write property test for Unicode normalization independence
    - **Property 2: Canonical JSON is Unicode-Normalization Independent**
    - **Validates: Requirements HSH-1.3, HSH-7.2**
  
  - [x] 7.3 Write property test for no extraneous whitespace
    - **Property 3: Canonical JSON Contains No Extraneous Whitespace**
    - **Validates: Requirements HSH-1.1, HSH-7.3**
  
  - [x] 7.4 Write property test for canonical preimage never panics
    - **Property 4: Canonical Preimage Never Panics on Valid Input**
    - **Validates: Requirements HSH-7.4, HSH-10.2**
  
  - [x] 7.5 Write property test for floats are rejected
    - **Property 5: Floats are Rejected**
    - **Validates: Requirements HSH-1.8, HSH-8.1**
  
  - [x] 7.6 Write property test for integers outside safe range are rejected
    - **Property 6: Integers Outside Safe Range are Rejected**
    - **Validates: Requirements HSH-1.9, HSH-8.2, HSH-8.3, HSH-8.4**

- [x] 8. Implement hash functions
  - [x] 8.1 Create hashes.rs with leaf_hash, node_hash, empty_root
    - Implement leaf_hash: prepend 0x00 to input bytes, apply SHA-256, return [u8; 32]
    - Implement node_hash: prepend 0x01 to left||right concatenation, apply SHA-256, return [u8; 32]
    - Implement empty_root: apply SHA-256 to empty string, return [u8; 32]
    - Use sha2 crate (Sha256 type)
    - _Requirements: HSH-3.1, HSH-3.2, HSH-3.3, HSH-4.1, HSH-4.2, HSH-4.3, HSH-4.4, HSH-5.1, HSH-13.6, HSH-13.7, HSH-13.8_
  
  - [x] 8.2 Write property test for leaf and node hashes differ for same input
    - **Property 7: Leaf and Node Hashes Differ for Same Input**
    - **Validates: Requirements HSH-8.9**

- [x] 9. Checkpoint - Run vector tests
  - Ensure all tests pass, ask the user if questions arise.

- [x] 10. Write example-based error and edge case tests
  - [x] 10.1 Create tests/rules.rs with all error case tests
    - Test FloatNotAllowed error with {"rate": 18.5}
    - Test FloatNotAllowed error with {"x": 1.0} (whole number with decimal point is still a float)
    - Test IntegerOutOfRange error with {"n": 9007199254740992} (2^53)
    - Test IntegerOutOfRange error with {"n": -9007199254740992} (-2^53)
    - Test acceptance of {"n": 9007199254740991} (2^53 - 1)
    - Test InvalidDocumentId error with uppercase UUID
    - Test DuplicateKeyAfterNormalization error with keys colliding after NFC
    - Test DuplicateKeyAfterNormalization error with key "é" (U+00E9) and key "e\u0301" in same object
    - Test DataOnDelete error
    - Test MissingDataOnPut error
    - _Requirements: HSH-8.1, HSH-8.2, HSH-8.3, HSH-8.4, HSH-8.5, HSH-8.6, HSH-2.4, HSH-2.5, HSH-6.8_
  
  - [x] 10.2 Add UTF-16 sorting edge case tests to rules.rs
    - Test that emoji U+1F600 (surrogate pair 0xD83D, 0xDE00) sorts BEFORE U+E000 (0xE000)
    - Test sorting of keys with BMP and non-BMP characters
    - _Requirements: HSH-8.7_
  
  - [x] 10.3 Add string escape tests to rules.rs
    - Test all escape sequences: \", \\, \b, \f, \n, \r, \t, \uXXXX
    - Verify control characters U+0000 to U+001F are escaped
    - Test control character U+001F is written as \u001f (lowercase hex)
    - Test forward slash "/" and Devanagari word "नमस्ते" are written raw with no escape
    - _Requirements: HSH-8.8_
  
  - [x] 10.4 Add domain separation test to rules.rs
    - Verify that same 32 bytes produce different hashes when used as leaf vs node input
    - _Requirements: HSH-8.9_

- [x] 11. Complete property-based test suite
  - [x] 11.1 Create tests/properties.rs with proptest configuration
    - Set ProptestConfig with minimum 256 cases per property
    - Implement custom generators: arb_preimage_input(), arb_unicode_string(), arb_safe_integer(), arb_json_value()
    - Configure regression tracking: save failed seeds in skeleton/crates/kyrbeis-hash/tests/regressions/
    - Ensure this folder is not git-ignored so regressions are committed
    - _Requirements: HSH-12.1, HSH-12.2, HSH-12.3_
  
  - [x] 11.2 Add all remaining property tests
    - Verify all 10 properties are implemented with requirement ID comments
    - Each test must include comment like "// proves HSH-X"
    - _Requirements: HSH-12.4, HSH-12.5, HSH-12.6, HSH-12.7_

- [x] 12. Checkpoint - Run full test suite
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 13. Create project documentation
  - Not done: no README.md exists at the repository root (`git ls-files` lists none). Still to write: a README.md at the root describing Kyrbeis as a tamper-evident ledger system built with Kiro for Kiroween 2026, with a brief description of the hashing kernel, example usage and build commands.
  - _Requirements: HSH-9.17_

- [x] 14. Final validation and quality checks
  - [x] 14.1 Run cargo fmt --check and fix formatting issues
    - _Requirements: HSH-11.1_
  
  - [x] 14.2 Run cargo clippy and fix all warnings
    - Use `cargo clippy --workspace --all-targets -- -D warnings`
    - _Requirements: HSH-11.2_
  
  - [x] 14.3 Verify all tests pass
    - Run `cargo test --workspace`
    - _Requirements: HSH-11.3, HSH-6.8_
  
  - [x] 14.4 Verify vector generation idempotence
    - Run `node skeleton/vectors/generate.mjs` twice
    - Run `git diff skeleton/vectors/vectors.json`
    - Verify no changes on second run
    - _Requirements: HSH-11.4_
  
  - [x] 14.5 Verify code quality constraints
    - Search for forbidden patterns: grep -r "unsafe" src/ (must find nothing)
    - Search for unwrap/expect in src/: grep -rnE '\.(unwrap|expect)\(' src/ (must find nothing)
    - Search for f32/f64: grep -r "f32\|f64" src/ (must find nothing)
    - Check file line counts: find src/ tests/ -name "*.rs" -exec wc -l {} \; (all must be <= 300 lines)
    - _Requirements: HSH-10.1, HSH-10.2, HSH-10.3, HSH-10.4, HSH-10.5, HSH-10.6, HSH-10.7_

- [ ] 15. Final checkpoint - Complete implementation
  - Not done: it is a user checkpoint (ensure all tests pass, ask the user if questions arise) and no recorded user go-ahead exists; box 13 is also still open.

## Notes

- The design is frozen forever - changing any hashing rule invalidates all historical digests
- Test-first approach: write failing tests, then implement to make them pass
- Every property test must include a comment like "// proves HSH-X" referencing requirements
- All 10 correctness properties from design.md must be built and must pass
- Vector generator must be completely independent (no Rust imports) and idempotent
- All six expected hash prefixes must match exactly: 6c2e50f3, 4555a266, eec918c0, 08442ae9, 58b0392b, e3b0c442
- UTF-16 sorting is critical: emoji U+1F600 sorts BEFORE U+E000 due to surrogate pair first code unit
- Integer boundary: 2^53-1 (9007199254740991) accepted, 2^53 (9007199254740992) rejected
- No unwrap/expect in src/, no unsafe, no f32/f64, no IO, no async, no files over 300 lines
- Use `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1"] },
    { "id": 1, "tasks": ["2.1", "2.2", "2.3"] },
    { "id": 2, "tasks": ["3.1", "3.2"] },
    { "id": 3, "tasks": ["4"] },
    { "id": 4, "tasks": ["6.1", "6.2"] },
    { "id": 5, "tasks": ["6.3", "6.4", "6.5", "7.1"] },
    { "id": 6, "tasks": ["7.2", "7.3", "7.4", "7.5", "7.6", "8.1"] },
    { "id": 7, "tasks": ["8.2", "10.1", "10.2", "10.3", "10.4"] },
    { "id": 8, "tasks": ["11.1"] },
    { "id": 9, "tasks": ["11.2", "13"] },
    { "id": 10, "tasks": ["14.1", "14.2", "14.3", "14.4", "14.5"] }
  ]
}
```

## Notes

- The 2^53 boundary tests were added in kiro-kit task 2.1 (`data_integer_boundary_rejects_two_pow_53_and_accepts_one_less` in Rust, `rejects 2^53 and accepts 2^53 - 1 in one data object` in TypeScript); no defect was found.
