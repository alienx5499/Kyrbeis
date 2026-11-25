// Frontier: the size of a tree and the roots of its perfect subtrees. Appending is a
// binary-counter increment, and the root is the edge folded from the smallest subtree.
use super::error::MerkleError;
use super::verify::Hash;
use kyrbeis_hash::{empty_root, node_hash};

/// The size of a tree and the roots of its perfect subtrees, enough to extend it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frontier {
    size: u64,
    edge: Vec<Hash>,
}

impl Frontier {
    /// The frontier of a tree with no leaves.
    pub fn empty() -> Self {
        Self {
            size: 0,
            edge: Vec::new(),
        }
    }

    /// Adds one leaf hash. Fails with `SizeOutOfRange`, changing nothing, at size `u64::MAX`.
    pub fn push(&mut self, leaf_hash: Hash) -> Result<(), MerkleError> {
        let next = self
            .size
            .checked_add(1)
            .ok_or(MerkleError::SizeOutOfRange)?;
        merge_in(&mut self.edge, self.size, leaf_hash);
        self.size = next;
        Ok(())
    }

    /// The number of leaves covered.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The roots of the perfect subtrees, largest first.
    pub fn edge(&self) -> &[Hash] {
        &self.edge
    }

    /// The root of the whole tree. The empty root when there are no leaves.
    pub fn root(&self) -> Hash {
        let mut smallest_first = self.edge.iter().rev();
        let Some(last) = smallest_first.next() else {
            return empty_root();
        };
        smallest_first.fold(*last, |acc, left| node_hash(left, &acc))
    }

    /// Rebuilds a frontier from stored parts. The list needs one hash per set bit of `size`.
    pub fn from_parts(size: u64, hashes: Vec<Hash>) -> Result<Self, MerkleError> {
        let expected = u64::from(size.count_ones());
        if u64::try_from(hashes.len()).ok() != Some(expected) {
            return Err(MerkleError::InvalidFrontier);
        }
        Ok(Self { size, edge: hashes })
    }

    /// The frontier of leaf hashes in order. Cannot fail.
    pub(crate) fn from_leaves(leaves: impl IntoIterator<Item = Hash>) -> Self {
        let mut edge = Vec::new();
        let mut size: u64 = 0;
        for leaf in leaves {
            merge_in(&mut edge, size, leaf);
            size = size.saturating_add(1);
        }
        Self { size, edge }
    }
}

/// Merge `leaf` into `edge`, given the size before the push. Never indexes.
fn merge_in(edge: &mut Vec<Hash>, size_before: u64, leaf: Hash) {
    let mut carry = leaf;
    let mut bits = size_before;
    while bits & 1 == 1 {
        let Some(left) = edge.pop() else { break };
        carry = node_hash(&left, &carry);
        bits >>= 1;
    }
    edge.push(carry);
}
