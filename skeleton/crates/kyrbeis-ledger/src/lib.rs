// Crate root: module declaration and crate-root re-exports only.
pub mod domain;

pub use domain::merkle::{
    ConsistencyProof, Frontier, Hash, InclusionProof, MerkleError, MerkleTree, verify_consistency,
    verify_inclusion,
};
