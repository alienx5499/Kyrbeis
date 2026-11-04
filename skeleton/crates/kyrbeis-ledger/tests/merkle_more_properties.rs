// More property tests for the Merkle module (the fifth test file, decision X6).
// Helpers are repeated from merkle_properties.rs on purpose: there is no shared module.
use kyrbeis_ledger::{
    ConsistencyProof, Hash, InclusionProof, MerkleTree, verify_consistency, verify_inclusion,
};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/merkle_more_properties.txt",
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

// Per case: one 300-leaf tree and a tree size `n` drawn by `size()` and raised to at least 2
// (a draw of 1 becomes 2). Four leaf indices `i` are drawn; for each, one inclusion proof is
// generated, the control (the leaf at `i` verifies) is asserted, and then EVERY other index
// `j` below `n` is tried with the proof for `i`. That is 4 proofs, 4 controls and
// 4 * (n - 1) wrong-leaf checks per case, each at most ceil(log2 n) hashes.
// Leaves are arbitrary 32-byte values, so equal leaves are practically never drawn; a `j`
// whose leaf equals leaf `i` is skipped with `continue` (the proof is then rightly valid)
// and counted, and the counts must add up so no `j` is silently lost.
// **Property 4: An inclusion proof does not verify another leaf** (Validates: MRK-2.7, MRK-4.7)
// Feature: merkle-proofs, Property 4: An inclusion proof does not verify another leaf
// proves MRK-2
proptest! {
    #![proptest_config(config())]
    #[test]
    fn an_inclusion_proof_does_not_verify_another_leaf(
        leaves in leaves(),
        n in size().prop_map(|n| n.max(2)),
        picks in prop::collection::vec(any::<prop::sample::Index>(), 4),
    ) {
        let tree = MerkleTree::from_leaves(leaves.clone());
        let size = u64::try_from(n).unwrap();
        let root = tree.root_at(size).unwrap();
        for pick in &picks {
            let i = pick.index(n);
            let proof = tree.inclusion_proof(u64::try_from(i).unwrap(), size).unwrap();
            // Control: the right leaf verifies, so the false results below are not vacuous.
            prop_assert!(verify_inclusion(&leaves[i], &proof, &root), "control, index {} size {}", i, n);
            let (mut checked, mut skipped) = (0usize, 0usize);
            for (j, other) in leaves.iter().take(n).enumerate() {
                if j == i {
                    continue;
                }
                if *other == leaves[i] {
                    skipped += 1;
                    continue;
                }
                prop_assert!(!verify_inclusion(other, &proof, &root), "leaf {} with proof for {}, size {}", j, i, n);
                checked += 1;
            }
            prop_assert_eq!(checked + skipped, n - 1, "every j accounted for, index {} size {}", i, n);
        }
    }
}

// Per case: one 300-leaf tree, a tree size `new` drawn by `size()`, and an `old` size drawn from
// 1 to `new` (so `old_size` is drawn by proptest: coverage of the size pairs is across cases,
// not exhaustive inside one case). For that one pair the original proof and the original root at
// `new` are generated once, the control (the unchanged old root verifies) is asserted, and then
// EVERY leaf index `i` below `old` is tried: bit `(bit + i) % 256` of leaf `i` is flipped in a
// copy of the old prefix (`bit` is drawn from 0..256, so the flipped bit varies by case and by
// leaf), a tree is built from that copy with `from_leaves`, and `verify_consistency` with the
// original proof and original new root must be false. That is `old` prefix rebuilds of at most
// `old - 1` `node_hash` calls each, so at most about 90,000 calls per case (at `old` = 300),
// plus one proof and one verifier call per leaf.
// **Property 6: A consistency proof does not verify a changed old journal** (Validates: MRK-2.9, MRK-4.8)
// Feature: merkle-proofs, Property 6: A consistency proof does not verify a changed old journal
// proves MRK-2
proptest! {
    #![proptest_config(config())]
    #[test]
    fn a_consistency_proof_does_not_verify_a_changed_old_journal(
        leaves in leaves(),
        new in size(),
        old_pick in any::<prop::sample::Index>(),
        bit in 0usize..256,
    ) {
        let old = old_pick.index(new) + 1;
        let tree = MerkleTree::from_leaves(leaves.clone());
        let (old_size, new_size) = (u64::try_from(old).unwrap(), u64::try_from(new).unwrap());
        let proof = tree.consistency_proof(old_size, new_size).unwrap();
        let old_root = tree.root_at(old_size).unwrap();
        let new_root = tree.root_at(new_size).unwrap();
        // Control: the unchanged old root verifies, so the false results below are not vacuous.
        prop_assert!(verify_consistency(&old_root, &new_root, &proof), "control, old {} new {}", old, new);
        for i in 0..old {
            let flipped_bit = (bit + i) % 256;
            let mut prefix = leaves[..old].to_vec();
            prefix[i][flipped_bit / 8] ^= 1 << (flipped_bit % 8);
            prop_assert!(prefix[i] != leaves[i], "leaf {} did change", i);
            let changed_root = MerkleTree::from_leaves(prefix).root_at(old_size).unwrap();
            prop_assert!(changed_root != old_root, "old root changed, leaf {} bit {}", i, flipped_bit);
            prop_assert!(
                !verify_consistency(&changed_root, &new_root, &proof),
                "changed leaf {} bit {}, old {} new {}", i, flipped_bit, old, new
            );
        }
    }
}

// Sizes for the verifier property: the full u64 range with the edges over-represented.
// 0, 1, u64::MAX, 2^63 and 2^53 are drawn on purpose, 0..=70 covers 2, 63, 64, 65 and the
// small sizes, and the two narrow bands sit next to 2^63 and u64::MAX.
fn wide_size() -> impl Strategy<Value = u64> {
    prop_oneof![
        1 => Just(0u64), 1 => Just(1u64), 1 => Just(u64::MAX), 1 => Just(1u64 << 63),
        1 => Just(1u64 << 53),
        2 => 0u64..=70,
        1 => (u64::MAX - 70)..=u64::MAX,
        1 => ((1u64 << 63) - 35)..=((1u64 << 63) + 35),
        3 => any::<u64>(),
    ]
}

// A path length from 0 to 1,000 (MRK-4.14). 0, 1, 2 and the lengths around the 65-hash cap
// (64, 65, 66) and the maximum 1,000 are drawn on purpose, 0..=70 covers the short and
// near-cap lengths, and 0..=1000 covers the rest.
fn path_len() -> impl Strategy<Value = usize> {
    prop_oneof![
        2 => Just(0usize), 1 => Just(1usize), 1 => Just(2usize),
        1 => Just(64usize), 1 => Just(65usize), 1 => Just(66usize), 1 => Just(1000usize),
        2 => 0usize..=70,
        2 => 0usize..=1000,
    ]
}

// A path of `path_len()` arbitrary 32-byte hashes.
fn path() -> impl Strategy<Value = Vec<Hash>> {
    path_len().prop_flat_map(|n| prop::collection::vec(any::<Hash>(), n))
}

// Per case: arbitrary `tree_size`, `leaf_index`, `old_size` and `new_size` from `wide_size()`,
// two independent arbitrary paths (one per verifier) and arbitrary leaf hash and roots.
// Two flags steer the draw towards the one accepted-by-design case: `tie` makes `new_size`
// equal to `old_size`, and `same_root` makes `new_root` equal to `old_root` and the leaf hash
// equal to the inclusion root. Both verifiers are called on every case; a panic fails the case.
// When the sizes or the path length rule a valid proof out (tree size 0, index at or above the
// size, old size 0, old size above new size, more than 65 hashes) the result must be false.
// Otherwise the inputs are unrelated, so the result must be false too, except the exact rules
// that are true by design: a tree of one leaf with an empty path and leaf hash equal to the
// root (inclusion), and equal sizes with an empty path and equal roots (consistency, MRK-4.9).
// Those two are asserted exactly (`got == rule`) instead of being skipped.
// **Property 7: The verifiers return false, never panic, on arbitrary input** (Validates: MRK-4.1, MRK-4.2, MRK-4.3, MRK-4.4, MRK-4.5, MRK-4.6, MRK-4.14)
// Feature: merkle-proofs, Property 7: The verifiers return false, never panic, on arbitrary input
// proves MRK-4
proptest! {
    #![proptest_config(config())]
    #[test]
    fn the_verifiers_return_false_and_never_panic_on_arbitrary_input(
        tree_size in wide_size(),
        leaf_index in wide_size(),
        old_size in wide_size(),
        new_pick in wide_size(),
        tie in any::<bool>(),
        same_root in any::<bool>(),
        inclusion_path in path(),
        consistency_path in path(),
        hashes in prop::collection::vec(any::<Hash>(), 4),
    ) {
        let new_size = if tie { old_size } else { new_pick };
        let (old_root, root) = (hashes[0], hashes[1]);
        let new_root = if same_root { old_root } else { hashes[2] };
        let leaf = if same_root { root } else { hashes[3] };

        let inclusion_len = inclusion_path.len();
        let inclusion = InclusionProof { leaf_index, tree_size, path: inclusion_path };
        let got = verify_inclusion(&leaf, &inclusion, &root);
        if tree_size == 0 || leaf_index >= tree_size || inclusion_len > 65 {
            prop_assert!(!got, "inclusion ruled out: size {} index {} path {}", tree_size, leaf_index, inclusion_len);
        } else {
            let rule = tree_size == 1 && inclusion_len == 0 && leaf == root;
            prop_assert_eq!(got, rule, "inclusion: size {} index {} path {}", tree_size, leaf_index, inclusion_len);
        }

        let consistency_len = consistency_path.len();
        let consistency = ConsistencyProof { old_size, new_size, path: consistency_path };
        let got = verify_consistency(&old_root, &new_root, &consistency);
        if old_size == 0 || old_size > new_size || consistency_len > 65 {
            prop_assert!(!got, "consistency ruled out: old {} new {} path {}", old_size, new_size, consistency_len);
        } else {
            let rule = old_size == new_size && consistency_len == 0 && old_root == new_root;
            prop_assert_eq!(got, rule, "consistency: old {} new {} path {}", old_size, new_size, consistency_len);
        }
    }
}

// Shows the two strategies above really produce the interesting cases: 4,000 draws from a
// fixed seed must contain every edge size, sizes outside all edges and bands, every
// chosen path length, and paths both below and above the 65-hash cap.
#[test]
fn the_verifier_strategies_draw_the_edges_and_the_path_lengths() {
    let mut runner = TestRunner::deterministic();
    let (sizes, lens) = (wide_size(), path_len());
    let mut seen_sizes = Vec::new();
    let mut seen_lens = Vec::new();
    for _ in 0..4000 {
        seen_sizes.push(sizes.new_tree(&mut runner).unwrap().current());
        seen_lens.push(lens.new_tree(&mut runner).unwrap().current());
    }
    for edge in [0, 1, 2, 63, 64, 1u64 << 53, 1u64 << 63, u64::MAX] {
        assert!(
            seen_sizes.contains(&edge),
            "size edge {edge} was never drawn"
        );
    }
    assert!(
        seen_sizes.iter().any(|&s| (71..(1u64 << 53)).contains(&s)),
        "no mid-range size"
    );
    assert!(
        seen_sizes
            .iter()
            .any(|&s| s > (1u64 << 63) + 35 && s < u64::MAX - 70),
        "no large size"
    );
    for len in [0usize, 1, 2, 64, 65, 66, 1000] {
        assert!(
            seen_lens.contains(&len),
            "path length {len} was never drawn"
        );
    }
    assert!(
        seen_lens.iter().any(|&l| (67..1000).contains(&l)),
        "no path length between 67 and 999"
    );
    assert!(
        seen_lens.iter().all(|&l| l <= 1000),
        "a path length above 1,000 was drawn"
    );
}
