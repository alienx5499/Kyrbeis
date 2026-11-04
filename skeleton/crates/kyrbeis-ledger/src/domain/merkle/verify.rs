// Proof records and the two verifiers: the iterative algorithms of RFC 9162
// sections 2.1.3.2 (inclusion) and 2.1.4.2 (consistency). They use only their
// arguments and `node_hash`; they never see the tree or the leaves.

use kyrbeis_hash::node_hash;

/// A 32-byte SHA-256 value: a leaf hash, a node hash or a root.
pub type Hash = [u8; 32];

/// A cap one above the 64 levels of a u64 size: a path for such a size needs at most 64
/// hashes. The loops below also stop when `s` reaches 0.
const MAX_PATH_LEN: usize = 65;

/// An inclusion proof: the leaf at `leaf_index` is in the tree of `tree_size` leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InclusionProof {
    pub leaf_index: u64,
    pub tree_size: u64,
    pub path: Vec<Hash>,
}

/// A consistency proof: the tree of `new_size` leaves contains the tree of `old_size` leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsistencyProof {
    pub old_size: u64,
    pub new_size: u64,
    pub path: Vec<Hash>,
}

/// Checks an inclusion proof without the tree (RFC 9162 section 2.1.3.2).
///
/// Returns false for every input that is not a valid proof, including `tree_size == 0`,
/// `leaf_index >= tree_size`, a path of more than 65 hashes, and a path whose length does
/// not fit the sizes. Never panics.
pub fn verify_inclusion(leaf_hash: &Hash, proof: &InclusionProof, root: &Hash) -> bool {
    // Step 1. This also rejects tree_size == 0, because no leaf_index is below 0.
    if proof.leaf_index >= proof.tree_size || proof.path.len() > MAX_PATH_LEN {
        return false;
    }
    let mut f = proof.leaf_index;
    let mut s = proof.tree_size - 1; // step 2. tree_size >= 1 here, so no underflow
    let mut r = *leaf_hash; // step 3
    for p in &proof.path {
        // step 4
        if s == 0 {
            return false; // 4a. more hashes than the sizes allow
        }
        if f & 1 == 1 || f == s {
            // 4b
            r = node_hash(p, &r);
            if f & 1 == 0 {
                // 4b ii. shift both until LSB(f) is set or f is 0
                while f & 1 == 0 && f != 0 {
                    f >>= 1;
                    s >>= 1;
                }
            }
        } else {
            r = node_hash(&r, p);
        }
        f >>= 1; // 4c
        s >>= 1;
    }
    s == 0 && r == *root // step 5
}

/// Checks a consistency proof without the tree (RFC 9162 section 2.1.4.2).
///
/// Equal sizes are accepted only with an empty path and equal roots. Returns false for
/// `old_size == 0`, `old_size > new_size`, a path of more than 65 hashes, and a path whose
/// length does not fit the sizes. Never panics.
pub fn verify_consistency(old_root: &Hash, new_root: &Hash, proof: &ConsistencyProof) -> bool {
    let (old, new) = (proof.old_size, proof.new_size);
    if old == 0 || old > new || proof.path.len() > MAX_PATH_LEN {
        return false;
    }
    if old == new {
        return proof.path.is_empty() && old_root == new_root;
    }
    // From here 0 < old < new.
    if proof.path.is_empty() {
        return false; // step 1
    }
    // Step 2 prepends old_root when old is a power of two. Instead of building a new
    // array, pick the starting hash and the rest of the path.
    let (start, rest): (Hash, &[Hash]) = if old.is_power_of_two() {
        (*old_root, proof.path.as_slice())
    } else {
        match proof.path.split_first() {
            Some((first, tail)) => (*first, tail),
            None => return false, // unreachable, the path is not empty
        }
    };
    let mut f = old - 1; // step 3. old >= 1, so no underflow
    let mut s = new - 1; // new > old >= 1, so no underflow
    while f & 1 == 1 {
        // step 4
        f >>= 1;
        s >>= 1;
    }
    let (mut fr, mut sr) = (start, start); // step 5
    for c in rest {
        // step 6
        if s == 0 {
            return false; // 6a
        }
        if f & 1 == 1 || f == s {
            // 6b
            fr = node_hash(c, &fr);
            sr = node_hash(c, &sr);
            if f & 1 == 0 {
                // 6b iii
                while f & 1 == 0 && f != 0 {
                    f >>= 1;
                    s >>= 1;
                }
            }
        } else {
            sr = node_hash(&sr, c);
        }
        f >>= 1; // 6c
        s >>= 1;
    }
    fr == *old_root && sr == *new_root && s == 0 // step 7
}
