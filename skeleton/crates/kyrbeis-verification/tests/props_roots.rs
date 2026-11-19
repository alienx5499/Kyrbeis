//! The one-pass digest roots equal the tree's root at each size (V-DIG.1).
use kyrbeis_ledger::{Hash, MerkleTree};
use kyrbeis_verification::domain::digests::roots_at;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::collections::BTreeSet;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_roots.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves V-DIG.1: a size the leaves do not reach has no root.
    #[test]
    fn one_pass_roots_match_root_at(
        n in 0usize..80,
        sizes in proptest::collection::btree_set(0u64..100, 0..12),
    ) {
        let leaves: Vec<Hash> = (0..n).map(|i| [u8::try_from(i % 251).unwrap(); 32]).collect();
        let tree = MerkleTree::from_leaves(leaves.clone());
        let roots = roots_at(&leaves, &sizes);
        let expected: BTreeSet<u64> = sizes.iter().copied().filter(|&s| s <= n as u64).collect();
        prop_assert_eq!(roots.keys().copied().collect::<BTreeSet<u64>>(), expected);
        for (size, root) in roots {
            prop_assert_eq!(Ok(root), tree.root_at(size));
        }
    }
}
