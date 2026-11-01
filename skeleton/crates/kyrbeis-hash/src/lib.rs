//! Kyrbeis hashing kernel: SHA-256-based Merkle tree hashing with RFC 8785 canonical JSON.
//!
//! This crate provides deterministic, tamper-evident fingerprints for ledger revisions.
//! All hashing rules are frozen forever; changing any rule invalidates all historical digests.

mod canonical;
mod error;
mod hashes;
mod preimage;

pub use canonical::canonical_preimage;
pub use error::HashError;
pub use hashes::{empty_root, leaf_hash, node_hash};
pub use preimage::{Meta, Op, PreimageInput};
