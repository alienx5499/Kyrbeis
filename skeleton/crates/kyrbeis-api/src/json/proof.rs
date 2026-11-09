//! Inclusion and consistency proofs.
use super::hex;
use kyrbeis_ledger::{ConsistencyProof, Hash, InclusionProof};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct InclusionJson {
    pub leaf_index: u64,
    pub tree_size: u64,
    pub leaf_hash: String,
    pub path: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConsistencyJson {
    pub old_size: u64,
    pub new_size: u64,
    pub path: Vec<String>,
}

pub fn inclusion_json(p: &InclusionProof, leaf: &Hash) -> InclusionJson {
    InclusionJson {
        leaf_index: p.leaf_index,
        tree_size: p.tree_size,
        leaf_hash: hex(leaf),
        path: p.path.iter().map(|h| hex(h)).collect(),
    }
}

pub fn consistency_json(p: &ConsistencyProof) -> ConsistencyJson {
    ConsistencyJson {
        old_size: p.old_size,
        new_size: p.new_size,
        path: p.path.iter().map(|h| hex(h)).collect(),
    }
}
