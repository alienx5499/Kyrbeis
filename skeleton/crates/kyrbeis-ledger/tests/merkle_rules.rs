// Named examples for the Merkle module: errors, roots, sizes and frontiers. The exhaustive
// grid is in merkle_proof_rules.rs and the deterministic sweeps are in merkle_sweeps.rs.
use kyrbeis_hash::{empty_root, leaf_hash, node_hash};
use kyrbeis_ledger::{Frontier, Hash, MerkleError, MerkleTree};

/// `n` distinct leaf hashes, leaf `i` being the hash of the bytes of `i`.
fn hashes(n: u64) -> Vec<Hash> {
    (0..n).map(|i| leaf_hash(&i.to_be_bytes())).collect()
}

const ALL: [MerkleError; 4] = [
    MerkleError::IndexOutOfRange,
    MerkleError::SizeOutOfRange,
    MerkleError::InvalidRange,
    MerkleError::InvalidFrontier,
];

// proves MRK-3.8, MRK-3.11
#[test]
fn display_is_not_empty_for_every_variant() {
    for e in ALL {
        assert!(!e.to_string().is_empty(), "{e:?} has an empty Display text");
    }
}

// proves MRK-3.11
#[test]
fn display_texts_differ_for_every_pair() {
    for (i, a) in ALL.iter().enumerate() {
        for b in &ALL[i + 1..] {
            assert_ne!(a.to_string(), b.to_string(), "{a:?} and {b:?} share a text");
        }
    }
}

// proves MRK-3.8
#[test]
fn error_converts_to_box_dyn_error_with_the_same_text() {
    for e in ALL {
        let boxed: Box<dyn std::error::Error> = e.into();
        assert!(!boxed.to_string().is_empty(), "{e:?} boxed text is empty");
        assert_eq!(boxed.to_string(), e.to_string(), "{e:?} boxed text differs");
    }
}

// proves MRK-1.1, MRK-1.9
#[test]
fn root_of_zero_leaves_is_the_empty_root() {
    let tree = MerkleTree::from_leaves(Vec::new());
    assert_eq!(tree.root_at(0), Ok(empty_root()), "root of zero leaves");
}

// proves MRK-1.2, MRK-1.9
#[test]
fn root_of_a_single_leaf_is_that_leaf() {
    let leaf = leaf_hash(b"only");
    let tree = MerkleTree::from_leaves(vec![leaf]);
    assert_eq!(tree.root_at(1), Ok(leaf), "root of one leaf");
}

// proves MRK-1.4
#[test]
fn root_at_zero_is_the_empty_root_on_a_tree_with_leaves() {
    let tree = MerkleTree::from_leaves(hashes(5));
    assert_eq!(
        tree.root_at(0),
        Ok(empty_root()),
        "root_at(0) with 5 leaves"
    );
}

// proves MRK-1.3, MRK-1.4
#[test]
fn root_at_the_leaf_count_succeeds_with_the_split_rule_root() {
    let h = hashes(4);
    let want = node_hash(&node_hash(&h[0], &h[1]), &node_hash(&h[2], &h[3]));
    assert_eq!(
        MerkleTree::from_leaves(h).root_at(4),
        Ok(want),
        "root_at(4)"
    );
}

// proves MRK-1.5
#[test]
fn root_at_above_the_leaf_count_fails_and_leaves_the_tree_unchanged() {
    let tree = MerkleTree::from_leaves(hashes(5));
    for size in [6, 7, u64::MAX] {
        assert_eq!(
            tree.root_at(size),
            Err(MerkleError::SizeOutOfRange),
            "root_at({size}) with 5 leaves"
        );
    }
    assert_eq!(
        tree,
        MerkleTree::from_leaves(hashes(5)),
        "tree changed by a failed root_at"
    );
}

// proves MRK-1.6
#[test]
fn from_leaves_and_push_give_the_same_tree_and_root() {
    let h = hashes(3);
    let want = node_hash(&node_hash(&h[0], &h[1]), &h[2]);
    let mut pushed = MerkleTree::new();
    for leaf in &h {
        pushed.push(*leaf);
    }
    let built = MerkleTree::from_leaves(h);
    assert_eq!(built, pushed, "from_leaves and new+push differ");
    assert_eq!(pushed.root_at(3), Ok(want), "pushed root at 3");
    assert_eq!(built.root_at(3), Ok(want), "from_leaves root at 3");
}

// proves MRK-1.7
#[test]
fn size_equals_the_leaf_count_as_u64() {
    for n in [0u64, 1, 2, 7, 300] {
        assert_eq!(
            MerkleTree::from_leaves(hashes(n)).size(),
            n,
            "size with {n} leaves"
        );
    }
}

// proves MRK-5.2
#[test]
fn empty_frontier_has_size_zero_no_edge_and_the_empty_root() {
    let f = Frontier::empty();
    assert_eq!(f.size(), 0, "size of the empty frontier");
    assert!(f.edge().is_empty(), "edge of the empty frontier");
    assert_eq!(f.root(), empty_root(), "root of the empty frontier");
}

// proves MRK-5.9
#[test]
fn from_parts_rejects_one_hash_too_few() {
    // (size, set bits): 1 -> 1, 5 -> 2, 7 -> 3, 256 -> 1.
    for (size, bits) in [(1u64, 1u64), (5, 2), (7, 3), (256, 1)] {
        // Control: the right count is accepted, so a blanket refusal cannot pass.
        assert!(
            Frontier::from_parts(size, hashes(bits)).is_ok(),
            "size {size} with {bits} hashes refused"
        );
        assert_eq!(
            Frontier::from_parts(size, hashes(bits - 1)),
            Err(MerkleError::InvalidFrontier),
            "size {size} with {} hashes",
            bits - 1
        );
    }
}

// proves MRK-5.9
#[test]
fn from_parts_rejects_one_hash_too_many() {
    for (size, bits) in [(0u64, 0u64), (1, 1), (4, 1), (7, 3), (u64::MAX, 64)] {
        // Control: the right count is accepted, so a blanket refusal cannot pass.
        assert!(
            Frontier::from_parts(size, hashes(bits)).is_ok(),
            "size {size} with {bits} hashes refused"
        );
        assert_eq!(
            Frontier::from_parts(size, hashes(bits + 1)),
            Err(MerkleError::InvalidFrontier),
            "size {size} with {} hashes",
            bits + 1
        );
    }
}

// proves MRK-5.5
#[test]
fn from_parts_accepts_size_zero_with_no_hashes() {
    assert_eq!(
        Frontier::from_parts(0, Vec::new()),
        Ok(Frontier::empty()),
        "from_parts(0, [])"
    );
}

// proves MRK-5.5, MRK-5.12
#[test]
fn a_size_one_frontier_returns_its_edge_hash_unchanged_as_the_root() {
    let leaf = leaf_hash(b"only");
    let parts =
        Frontier::from_parts(1, vec![leaf]).map(|f| (f.size(), f.edge().to_vec(), f.root()));
    assert_eq!(
        parts,
        Ok((1, vec![leaf], leaf)),
        "size-1 frontier: size, edge, root"
    );
    let mut pushed = Frontier::empty();
    assert_eq!(pushed.push(leaf), Ok(()), "push onto the empty frontier");
    assert_eq!(pushed.root(), leaf, "root after one push");
}

// Covers design decision X2 (push at size u64::MAX); it is not a requirement ID.
#[test]
fn push_at_size_u64_max_fails_and_leaves_the_frontier_unchanged() {
    let made = Frontier::from_parts(u64::MAX, hashes(64));
    assert!(made.is_ok(), "64 hashes for 64 set bits refused: {made:?}");
    let mut f = made.unwrap_or_else(|_| Frontier::empty());
    let before = f.clone();
    assert_eq!(
        f.push(leaf_hash(b"one too many")),
        Err(MerkleError::SizeOutOfRange),
        "push at size u64::MAX"
    );
    assert_eq!(f, before, "frontier changed by a failed push");
}
