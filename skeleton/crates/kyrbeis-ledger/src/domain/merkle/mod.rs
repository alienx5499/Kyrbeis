// Merkle module: declarations and re-exports only.
mod error;
mod frontier;
mod tree;
mod verify;

pub use error::MerkleError;
pub use frontier::Frontier;
pub use tree::MerkleTree;
pub use verify::{ConsistencyProof, Hash, InclusionProof, verify_consistency, verify_inclusion};
