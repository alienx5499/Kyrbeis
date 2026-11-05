//! Fixed maximums the parser enforces while it reads (ANC-8.4).

/// Largest accepted input, in bytes.
pub const MAX_TOTAL_SIZE: usize = 1 << 20;
/// Largest number of tree nodes (operations plus attestations).
pub const MAX_OPS: usize = 4096;
/// Longest operation argument or attestation payload, in bytes.
pub const MAX_ARG_LEN: usize = 4096;
/// Deepest nesting of the operation tree.
pub const MAX_DEPTH: usize = 256;
