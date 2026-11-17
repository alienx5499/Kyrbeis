// Property tests for the Merkle module, checked against independent models.
use kyrbeis_hash::{empty_root, node_hash};
use kyrbeis_ledger::{
    ConsistencyProof, Frontier, Hash, MerkleError, MerkleTree, verify_consistency, verify_inclusion,
};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/merkle_properties.txt",
        ))),
        ..ProptestConfig::default()
    }
}

// 300 arbitrary leaf hashes, built into ONE MerkleTree per case.
fn leaves() -> impl Strategy<Value = Vec<Hash>> {
    prop::collection::vec(any::<Hash>(), 300)
}

// A tree size from 1 to 300, biased: small sizes find most shape bugs, sizes around
// powers of two are where the split point changes, and the full range is still drawn.
fn size() -> impl Strategy<Value = usize> {
    prop_oneof![
        3 => 1usize..=64,
        2 => prop::sample::select(vec![
            1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
            127, 128, 129, 255, 256, 257, 299, 300,
        ]),
        2 => 1usize..=300,
    ]
}

/// Independent model: the RFC 9162 section 2.1.2 stack algorithm. Entry `n` of the
/// result is the root of the first `n` leaves, for `n` from 0 to `leaves.len()`.
fn model_roots(leaves: &[Hash]) -> Vec<Hash> {
    let mut stack: Vec<Hash> = Vec::new();
    let mut roots = vec![empty_root()];
    for (i, leaf) in leaves.iter().enumerate() {
        stack.push(*leaf);
        // The stack holds one subtree per set bit of the count; merge while the new
        // count (i + 1) has trailing zero bits.
        let mut count = i + 1;
        while count % 2 == 0 {
            if let (Some(right), Some(left)) = (stack.pop(), stack.pop()) {
                stack.push(node_hash(&left, &right));
            }
            count /= 2;
        }
        // Root of the current prefix: fold the stack from the right.
        let mut parts = stack.iter().rev();
        let mut acc = *parts.next().unwrap_or(&[0; 32]);
        for left in parts {
            acc = node_hash(left, &acc);
        }
        roots.push(acc);
    }
    roots
}

// Feature: merkle-proofs, Property 1: Root agrees with an independent model, however the tree is built
// proves MRK-1
proptest! {
    #![proptest_config(config())]
    #[test]
    fn root_agrees_with_the_stack_model_however_the_tree_is_built(
        leaves in leaves(),
        k in size(),
    ) {
        let model = model_roots(&leaves);
        let built = MerkleTree::from_leaves(leaves.clone());
        let mut pushed = MerkleTree::new();
        for leaf in &leaves {
            pushed.push(*leaf);
        }
        prop_assert_eq!(&built, &pushed, "from_leaves and new+push differ");
        let len = u64::try_from(leaves.len()).unwrap();
        prop_assert_eq!(built.size(), len, "size of from_leaves tree");
        prop_assert_eq!(pushed.size(), len, "size of pushed tree");
        for (n, want) in model.iter().enumerate() {
            let size = u64::try_from(n).unwrap();
            prop_assert_eq!(built.root_at(size), Ok(*want), "from_leaves root at {}", n);
            prop_assert_eq!(pushed.root_at(size), Ok(*want), "pushed root at {}", n);
        }
        prop_assert_eq!(built.root_at(0), Ok(empty_root()), "root_at(0)");
        prop_assert_eq!(built.root_at(1), Ok(leaves[0]), "root_at(1) is the first leaf");
        // A prefix root equals the root of a tree built from only those leaves.
        let prefix = MerkleTree::from_leaves(leaves[..k].to_vec());
        let size = u64::try_from(k).unwrap();
        prop_assert_eq!(prefix.root_at(size), built.root_at(size), "prefix tree root at {}", k);
    }
}

// Per case: one 300-leaf tree and a list size `n` drawn by `size()`. Every leaf index below
// `n` and every one of its 256 bits is flipped: `n * 256` verify_inclusion calls, checked
// against the original root. Three sampled pairs are also rebuilt with from_leaves.
// **Property 2: Flipping one bit of a leaf hash changes the root** (Validates: MRK-1.8)
// Feature: merkle-proofs, Property 2: Flipping one bit of a leaf hash changes the root
// proves MRK-1
proptest! {
    #![proptest_config(config())]
    #[test]
    fn flipping_one_bit_of_a_leaf_hash_changes_the_root(
        leaves in leaves(),
        n in size(),
        picks in prop::collection::vec((any::<prop::sample::Index>(), 0usize..256), 3),
    ) {
        let tree = MerkleTree::from_leaves(leaves.clone());
        let size = u64::try_from(n).unwrap();
        let root = tree.root_at(size).unwrap();
        for (i, leaf) in leaves.iter().take(n).enumerate() {
            let proof = tree.inclusion_proof(u64::try_from(i).unwrap(), size).unwrap();
            // Positive control: the unflipped leaf verifies, so an always-false verifier fails.
            prop_assert!(verify_inclusion(leaf, &proof, &root), "control: leaf {} size {}", i, n);
            for bit in 0..256usize {
                let mut flipped = *leaf;
                flipped[bit / 8] ^= 1 << (bit % 8);
                prop_assert!(!verify_inclusion(&flipped, &proof, &root), "leaf {} bit {} size {}", i, bit, n);
            }
        }
        for (index, bit) in &picks {
            let i = index.index(n);
            let mut copy = leaves[..n].to_vec();
            copy[i][bit / 8] ^= 1 << (bit % 8);
            let rebuilt = MerkleTree::from_leaves(copy).root_at(size).unwrap();
            prop_assert_ne!(rebuilt, root, "rebuilt root, leaf {} bit {} size {}", i, bit, n);
        }
    }
}

// Feature: merkle-proofs, Property 9: The frontier root equals the tree root at every size
// proves MRK-5
proptest! {
    #![proptest_config(config())]
    #[test]
    fn frontier_root_equals_tree_root_at_every_size(leaves in leaves()) {
        let mut frontier = Frontier::empty();
        let mut tree = MerkleTree::new();
        for (i, leaf) in leaves.iter().enumerate() {
            let n = i + 1;
            let size = u64::try_from(n).unwrap();
            prop_assert_eq!(frontier.push(*leaf), Ok(()), "push of leaf {}", i);
            tree.push(*leaf);
            prop_assert_eq!(frontier.size(), size, "frontier size at {}", n);
            prop_assert_eq!(
                u64::try_from(frontier.edge().len()).unwrap(),
                u64::from(size.count_ones()),
                "edge length at {}", n
            );
            let tree_root = tree.root_at(size).unwrap();
            prop_assert_eq!(frontier.root(), tree_root, "pushed frontier root at {}", n);
            // The first edge hash is the largest perfect subtree, a prefix of the leaves.
            let largest = 1u64 << size.ilog2();
            prop_assert_eq!(frontier.edge().first().copied(), tree.root_at(largest).ok(),
                "largest subtree at {}", n);
            // Independent check of every edge hash, highest set bit first: it is the root of
            // a tree built afresh from the matching perfect span of the leaves.
            let mut start = 0usize;
            let bits = (0..u64::BITS).rev().filter(|b| (size >> b) & 1 == 1);
            for (edge, bit) in frontier.edge().iter().zip(bits) {
                let len = 1usize << bit;
                let span = MerkleTree::from_leaves(leaves[start..start + len].to_vec());
                prop_assert_eq!(span.root_at(1u64 << bit), Ok(*edge), "span {}+{} at {}", start, len, n);
                start += len;
            }
            let rebuilt = Frontier::from_parts(size, frontier.edge().to_vec());
            prop_assert_eq!(rebuilt.as_ref(), Ok(&frontier), "from_parts rebuild at {}", n);
            prop_assert_eq!(rebuilt.map(|f| f.root()), Ok(tree_root), "rebuilt root at {}", n);
            prop_assert_eq!(&tree.frontier(), &frontier, "tree frontier at {}", n);
        }
    }
}

// Sizes for the from_parts property: the edges and powers of two over-represented.
fn wide_size() -> impl Strategy<Value = u64> {
    prop_oneof![
        1 => Just(0u64), 1 => Just(u64::MAX), 1 => Just(1u64 << 63),
        2 => 0u64..1024,
        4 => any::<u64>(),
    ]
}

// Feature: merkle-proofs, Property 10: from_parts accepts exactly the right number of hashes
// proves MRK-5
proptest! {
    #![proptest_config(config())]
    #[test]
    fn from_parts_accepts_exactly_count_ones_hashes(
        size in wide_size(),
        count in 0usize..=70,
        exact in any::<bool>(),
        pool in prop::collection::vec(any::<Hash>(), 70),
    ) {
        // Half the draws use the exact count so the accepting branch is exercised.
        let want = usize::try_from(size.count_ones()).unwrap();
        let hashes = pool[..if exact { want } else { count }].to_vec();
        let result = Frontier::from_parts(size, hashes.clone());
        if hashes.len() == want {
            let parts = result.map(|f| (f.size(), f.edge().to_vec()));
            prop_assert_eq!(parts, Ok((size, hashes)), "size {} with the exact count", size);
        } else {
            prop_assert_eq!(result, Err(MerkleError::InvalidFrontier),
                "size {} with {} hashes", size, hashes.len());
        }
    }
}

// Per case: one 300-leaf tree and one tree size `n` drawn by `size()`; every leaf index
// below `n` is checked. That is `n` proofs and `n` verify_inclusion calls per case.
// Feature: merkle-proofs, Property 3: Generated inclusion proofs verify and stay short
// proves MRK-2
proptest! {
    #![proptest_config(config())]
    #[test]
    fn generated_inclusion_proofs_verify_and_stay_short(leaves in leaves(), n in size()) {
        let tree = MerkleTree::from_leaves(leaves.clone());
        let size = u64::try_from(n).unwrap();
        let root = tree.root_at(size).unwrap();
        // ceil(log2(size)) in integers; zero for a size of 1.
        let max_len = usize::try_from(u64::BITS - (size - 1).leading_zeros()).unwrap();
        for (i, leaf) in leaves.iter().take(n).enumerate() {
            let index = u64::try_from(i).unwrap();
            let proof = tree.inclusion_proof(index, size).unwrap();
            prop_assert_eq!((proof.leaf_index, proof.tree_size), (index, size), "fields, index {} size {}", i, n);
            prop_assert!(proof.path.len() <= max_len, "path of {} for index {} size {}", proof.path.len(), i, n);
            prop_assert!(verify_inclusion(leaf, &proof, &root), "index {} size {}", i, n);
        }
    }
}

// Per case: one 300-leaf tree and one `new_size` drawn by `size()`; every `old_size`
// from 1 to `new_size` is checked. That is `new_size` proofs and `new_size`
// verify_consistency calls per case, at most 300.
// Feature: merkle-proofs, Property 5: Generated consistency proofs verify
// proves MRK-2
proptest! {
    #![proptest_config(config())]
    #[test]
    fn generated_consistency_proofs_verify(leaves in leaves(), n in size()) {
        let tree = MerkleTree::from_leaves(leaves);
        let new_size = u64::try_from(n).unwrap();
        let new_root = tree.root_at(new_size).unwrap();
        for old_size in 1..=new_size {
            let old_root = tree.root_at(old_size).unwrap();
            let proof = tree.consistency_proof(old_size, new_size).unwrap();
            prop_assert_eq!((proof.old_size, proof.new_size), (old_size, new_size), "fields");
            prop_assert_eq!(proof.path.is_empty(), old_size == new_size, "empty path, ({}, {})", old_size, new_size);
            prop_assert!(verify_consistency(&old_root, &new_root, &proof), "({}, {})", old_size, new_size);
        }
    }
}

// Hardening Property 1. Per case: a 64-leaf tree and size n; each proof (old, n) with one path hash
// bit-flipped is rejected; for old = 1, a path cut to k hashes against the first 2^k leaves' root too.
// proves MRK-5
proptest! {
    #![proptest_config(config())]
    #[test]
    fn consistency_rejects_each_flipped_path_hash_up_to_64(
        leaves in prop::collection::vec(any::<Hash>(), 64), n in 1u64..=64, bit in 0usize..256,
    ) {
        let tree = MerkleTree::from_leaves(leaves); let new_root = tree.root_at(n).unwrap();
        for old in 1..=n {
            let (old_root, proof) = (tree.root_at(old).unwrap(), tree.consistency_proof(old, n).unwrap());
            prop_assert!(verify_consistency(&old_root, &new_root, &proof), "control ({}, {})", old, n);
            for at in 0..proof.path.len() {
                let mut bad = proof.clone(); bad.path[at][bit / 8] ^= 1 << (bit % 8);
                prop_assert!(!verify_consistency(&old_root, &new_root, &bad), "({}, {}) hash {}", old, n, at);
            }
        }
        let full = tree.consistency_proof(1, n).unwrap(); for k in 1..full.path.len() {
            let short = ConsistencyProof { path: full.path[..k].to_vec(), ..full.clone() };
            let (one, inner) = (tree.root_at(1).unwrap(), tree.root_at(1u64 << k).unwrap());
            prop_assert!(!verify_consistency(&one, &inner, &short), "cut {} of n {}", k, n);
        }
    }
}
