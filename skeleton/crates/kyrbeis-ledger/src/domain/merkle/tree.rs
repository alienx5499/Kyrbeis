// MerkleTree: construction, split point, roots, frontier and proof generation
// (RFC 6962 PATH and SUBPROOF over slices of the stored leaves).
use super::error::MerkleError;
use super::frontier::Frontier;
use super::verify::{ConsistencyProof, Hash, InclusionProof};
use kyrbeis_hash::{empty_root, node_hash};

/// The RFC 6962 tree over leaf hashes in journal order.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MerkleTree {
    leaves: Vec<Hash>,
}

impl MerkleTree {
    /// A tree with no leaves.
    pub fn new() -> Self {
        Self { leaves: Vec::new() }
    }

    /// A tree over the given leaf hashes.
    pub fn from_leaves(leaves: Vec<Hash>) -> Self {
        Self { leaves }
    }

    /// Appends one leaf hash.
    pub fn push(&mut self, leaf: Hash) {
        self.leaves.push(leaf);
    }

    /// The number of leaves.
    pub fn size(&self) -> u64 {
        u64::try_from(self.leaves.len()).unwrap_or(u64::MAX)
    }

    /// The root over the first `size` leaves, or `SizeOutOfRange`.
    pub fn root_at(&self, size: u64) -> Result<Hash, MerkleError> {
        Ok(subtree_root(self.prefix(size)?))
    }

    /// The first `size` leaves, or `SizeOutOfRange`. The only place a u64 size becomes an index.
    fn prefix(&self, size: u64) -> Result<&[Hash], MerkleError> {
        let n = usize::try_from(size).map_err(|_| MerkleError::SizeOutOfRange)?;
        self.leaves.get(..n).ok_or(MerkleError::SizeOutOfRange)
    }

    /// An inclusion proof (RFC 6962 PATH) for the leaf at `leaf_index` in the first
    /// `tree_size` leaves. Checks on the arguments alone run first (`IndexOutOfRange`),
    /// then the size against the leaf count (`SizeOutOfRange`).
    pub fn inclusion_proof(
        &self,
        leaf_index: u64,
        tree_size: u64,
    ) -> Result<InclusionProof, MerkleError> {
        if leaf_index >= tree_size {
            return Err(MerkleError::IndexOutOfRange);
        }
        let leaves = self.prefix(tree_size)?;
        // Unreachable failure: leaf_index is below tree_size, which already fit in a usize.
        let m = usize::try_from(leaf_index).map_err(|_| MerkleError::IndexOutOfRange)?;
        let mut path = Vec::new();
        build_path(m, leaves, &mut path);
        Ok(InclusionProof {
            leaf_index,
            tree_size,
            path,
        })
    }

    /// A consistency proof (RFC 6962 SUBPROOF) from the first `old_size` leaves to the first
    /// `new_size` leaves. Argument checks first (`InvalidRange`), then `SizeOutOfRange`.
    /// `old_size == new_size` gives an empty path.
    pub fn consistency_proof(
        &self,
        old_size: u64,
        new_size: u64,
    ) -> Result<ConsistencyProof, MerkleError> {
        if old_size == 0 || old_size > new_size {
            return Err(MerkleError::InvalidRange);
        }
        let leaves = self.prefix(new_size)?;
        // Unreachable failure: old_size is at most new_size, which already fit in a usize.
        let m = usize::try_from(old_size).map_err(|_| MerkleError::InvalidRange)?;
        let mut path = Vec::new();
        build_subproof(m, leaves, true, &mut path);
        Ok(ConsistencyProof {
            old_size,
            new_size,
            path,
        })
    }

    /// The frontier of this tree: its size and the roots of its perfect subtrees.
    pub fn frontier(&self) -> Frontier {
        Frontier::from_leaves(self.leaves.iter().copied())
    }
}

/// Largest power of two strictly less than n. None when n < 2.
fn split_point(n: usize) -> Option<usize> {
    let bit = n.checked_sub(1)?.checked_ilog2()?;
    1usize.checked_shl(bit)
}

/// (left, right) at the split point. None when there are fewer than 2 leaves.
fn split(leaves: &[Hash]) -> Option<(&[Hash], &[Hash])> {
    let k = split_point(leaves.len())?;
    leaves.split_at_checked(k)
}

/// RFC 6962 PATH(m, D[n]): appends the sibling hashes from the leaf `m` up to the root.
/// One leaf gives an empty path. Depth of recursion is ceil(log2 n).
fn build_path(m: usize, leaves: &[Hash], out: &mut Vec<Hash>) {
    let Some((left, right)) = split(leaves) else {
        return;
    };
    if m < left.len() {
        build_path(m, left, out);
        out.push(subtree_root(right));
    } else {
        build_path(m.saturating_sub(left.len()), right, out);
        out.push(subtree_root(left));
    }
}

/// RFC 6962 SUBPROOF(m, D[n], b). `b` is true only on the path that still starts at the
/// first leaf of the tree the proof was asked for, where the verifier already knows the root.
fn build_subproof(m: usize, leaves: &[Hash], b: bool, out: &mut Vec<Hash>) {
    if m == leaves.len() {
        if !b {
            out.push(subtree_root(leaves));
        }
        return;
    }
    let Some((left, right)) = split(leaves) else {
        return;
    };
    if m <= left.len() {
        build_subproof(m, left, b, out);
        out.push(subtree_root(right));
    } else {
        build_subproof(m.saturating_sub(left.len()), right, false, out);
        out.push(subtree_root(left));
    }
}

/// RFC 6962 MTH over a slice of leaf hashes.
fn subtree_root(leaves: &[Hash]) -> Hash {
    match split(leaves) {
        Some((left, right)) => node_hash(&subtree_root(left), &subtree_root(right)),
        None => leaves.first().copied().unwrap_or_else(empty_root),
    }
}
