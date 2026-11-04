// Proof-generation errors, the Property 8 grid and the verifier rules for the Merkle module.
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::{
    ConsistencyProof, Hash, InclusionProof, MerkleError, MerkleTree, verify_consistency,
    verify_inclusion,
};

/// `n` distinct leaf hashes, leaf `i` being the hash of the bytes of `i`.
fn hashes(n: u64) -> Vec<Hash> {
    (0..n).map(|i| leaf_hash(&i.to_be_bytes())).collect()
}

type Out = Result<(), MerkleError>;
const IX: Out = Err(MerkleError::IndexOutOfRange);
const SZ: Out = Err(MerkleError::SizeOutOfRange);
const RG: Out = Err(MerkleError::InvalidRange);

/// Outcomes of `inclusion_proof(a, b)`, `consistency_proof(a, b)` and `root_at(a)`.
fn outcomes(t: &MerkleTree, a: u64, b: u64) -> [Out; 3] {
    let inclusion = t.inclusion_proof(a, b).map(|_| ());
    let consistency = t.consistency_proof(a, b).map(|_| ());
    [inclusion, consistency, t.root_at(a).map(|_| ())]
}

/// The rules of MRK-3 for `n` leaves: checks on the arguments alone, then the leaf count.
fn oracle(a: u64, b: u64, n: u64) -> [Out; 3] {
    let fit = |size: u64| if size > n { SZ } else { Ok(()) };
    let inclusion = if a >= b { IX } else { fit(b) };
    let consistency = if a == 0 || a > b { RG } else { fit(b) };
    [inclusion, consistency, fit(a)]
}

// proves MRK-3.1, MRK-3.2, MRK-3.3, MRK-3.4, MRK-3.5, MRK-3.7, MRK-3.9
#[test]
fn boundary_inputs_give_only_their_own_error() {
    // (leaves, 0 = inclusion_proof / 1 = consistency_proof, a, b, outcome).
    // root_at above the size: `root_at_above_the_leaf_count_fails_and_leaves_the_tree_unchanged`, merkle_rules.rs.
    let cases: [(u64, usize, u64, u64, Out); 12] = [
        (5, 0, 5, 5, IX),
        (5, 0, 0, 0, IX),
        (5, 0, 0, 6, SZ),
        (5, 0, 4, 5, Ok(())),
        (5, 1, 0, 5, RG),
        (5, 1, 4, 3, RG),
        (5, 1, 1, 6, SZ),
        (5, 1, 5, 5, Ok(())),
        (5, 1, 0, 0, RG),
        (5, 1, 6, 6, SZ),
        (2, 0, 5, 3, IX),
        (2, 1, 0, 9, RG),
    ];
    for (n, call, a, b, want) in cases {
        let got = outcomes(&MerkleTree::from_leaves(hashes(n)), a, b)[call];
        assert_eq!(got, want, "{n} leaves, call {call}, args ({a}, {b})");
    }
}

// proves MRK-3
#[test]
fn every_leaf_count_and_argument_matches_the_oracle() {
    let empty = MerkleTree::new();
    for n in 0..=40 {
        let tree = MerkleTree::from_leaves(hashes(n));
        for (a, b) in (0..=45).flat_map(|a| (0..=45).map(move |b| (a, b))) {
            let (got, base) = (outcomes(&tree, a, b), outcomes(&empty, a, b));
            assert_eq!(got, oracle(a, b, n), "{n} leaves, args ({a}, {b})");
            for (g, e) in got.iter().zip(&base) {
                if *e == IX || *e == RG {
                    assert_eq!(g, e, "{n} leaves, args ({a}, {b}) differ from 0 leaves");
                }
            }
        }
        let same = MerkleTree::from_leaves(hashes(n));
        assert_eq!(tree, same, "tree with {n} leaves changed by the calls");
    }
}

// proves MRK-2.1, MRK-2.10
#[test]
fn inclusion_proof_carries_its_arguments_and_has_at_most_ceil_log2_hashes() {
    let tree = MerkleTree::from_leaves(hashes(64));
    for size in 1..=64u64 {
        // ceil(log2(size)) in integers; at least one hash once there are two leaves.
        let hi = usize::try_from(u64::BITS - (size - 1).leading_zeros()).unwrap_or(0);
        for i in 0..size {
            let got = tree.inclusion_proof(i, size);
            let seen = got.map(|p| {
                (
                    p.leaf_index,
                    p.tree_size,
                    (usize::from(size > 1)..=hi).contains(&p.path.len()),
                )
            });
            assert_eq!(seen, Ok((i, size, true)), "inclusion_proof({i}, {size})");
        }
    }
}

// proves MRK-2.2, MRK-2.11
#[test]
fn consistency_proof_to_the_same_size_has_an_empty_path() {
    let tree = MerkleTree::from_leaves(hashes(40));
    for m in 1..40 {
        let len = |a, b| {
            tree.consistency_proof(a, b)
                .map(|p| (p.old_size, p.new_size, p.path.len()))
        };
        assert_eq!(len(m, m), Ok((m, m, 0)), "({m}, {m})");
        // Control: a step to a larger size needs at least one hash.
        assert!(
            len(m, m + 1).is_ok_and(|(_, _, n)| n > 0),
            "({m}, {})",
            m + 1
        );
    }
}

/// `h` with bit `bit` flipped (bit 0 is the lowest bit of byte 0; `bit` wraps at 256).
fn flip(h: &Hash, bit: usize) -> Hash {
    let mut out = *h;
    out[bit / 8 % 32] ^= 1 << (bit % 8);
    out
}

fn consistency(old_size: u64, new_size: u64, path: Vec<Hash>) -> ConsistencyProof {
    ConsistencyProof {
        old_size,
        new_size,
        path,
    }
}

// proves MRK-4.9, MRK-4.10, MRK-4.11
#[test]
fn equal_sizes_verify_only_with_an_empty_path_and_equal_roots() {
    let h = hashes(2);
    for size in [1, 2, 7, 64, u64::MAX] {
        // Control: equal roots verify. Each check below changes one thing about it.
        let ok = verify_consistency(&h[0], &h[0], &consistency(size, size, vec![]));
        assert!(ok, "equal roots, size {size}");
        let unequal = verify_consistency(&h[0], &h[1], &consistency(size, size, vec![]));
        assert!(!unequal, "unequal roots, size {size}");
        let path = consistency(size, size, vec![h[1]]);
        assert!(
            !verify_consistency(&h[0], &h[0], &path),
            "extra hash, size {size}"
        );
    }
}

// proves MRK-4.5, MRK-4.6, MRK-4.13
#[test]
fn consistency_rejects_zero_old_size_and_old_size_above_new_size() {
    let tree = MerkleTree::from_leaves(hashes(7));
    let (old_root, new_root) = (tree.root_at(3).unwrap(), tree.root_at(7).unwrap());
    let good = tree.consistency_proof(3, 7).unwrap();
    // Control: the proof is valid before any change.
    assert!(
        verify_consistency(&old_root, &new_root, &good),
        "valid 3 to 7"
    );
    for (old, new) in [(0, 7), (8, 7), (7, 3), (4, 3)] {
        let bad = consistency(old, new, good.path.clone());
        assert!(
            !verify_consistency(&old_root, &new_root, &bad),
            "({old}, {new})"
        );
    }
    // Zero old size with an empty path and equal roots, and the swapped roots of a valid pair.
    let zero = consistency(0, 0, vec![]);
    assert!(!verify_consistency(&new_root, &new_root, &zero), "(0, 0)");
    let swapped = consistency(7, 3, vec![]);
    assert!(
        !verify_consistency(&new_root, &old_root, &swapped),
        "(7, 3) swapped"
    );
}

// proves MRK-2.3, MRK-4.2, MRK-4.3, MRK-4.4, MRK-4.7, MRK-4.12
#[test]
fn inclusion_rejects_every_damaged_proof_for_sizes_1_to_64() {
    let leaves = hashes(64);
    let tree = MerkleTree::from_leaves(leaves.clone());
    let stranger = leaf_hash(b"not a leaf of the tree");
    for n in 1..=64usize {
        let size = u64::try_from(n).unwrap();
        let root = tree.root_at(size).unwrap();
        for (i, leaf) in leaves.iter().take(n).enumerate() {
            let index = u64::try_from(i).unwrap();
            let proof = tree.inclusion_proof(index, size).unwrap();
            let rejects = |p: &InclusionProof, l: &Hash, r: &Hash, what: &str| {
                assert!(!verify_inclusion(l, p, r), "{what}, index {i}, size {n}");
            };
            // Control: the proof is valid before any change.
            assert!(
                verify_inclusion(leaf, &proof, &root),
                "valid, index {i}, size {n}"
            );
            rejects(&proof, &stranger, &root, "wrong leaf hash");
            rejects(&proof, leaf, &flip(&root, i), "wrong root");
            let at_size = InclusionProof {
                leaf_index: size,
                ..proof.clone()
            };
            rejects(&at_size, leaf, &root, "leaf_index equal to tree_size");
            let mut longer = proof.clone();
            longer.path.push(*leaf);
            rejects(&longer, leaf, &root, "one extra hash");
            let mut shorter = proof.clone();
            if shorter.path.pop().is_some() {
                rejects(&shorter, leaf, &root, "last hash removed");
            }
            for pos in 0..proof.path.len() {
                let mut flipped = proof.clone();
                flipped.path[pos] = flip(&proof.path[pos], i + pos);
                rejects(
                    &flipped,
                    leaf,
                    &root,
                    &format!("bit flipped at position {pos}"),
                );
            }
        }
    }
}

// proves MRK-4.1, MRK-4.2, MRK-4.4
#[test]
fn size_zero_and_paths_longer_than_65_hashes_are_rejected() {
    let leaf = hashes(1)[0];
    // Control: the same fields with tree_size 1 verify; only the size differs.
    let one = InclusionProof {
        leaf_index: 0,
        tree_size: 1,
        path: vec![],
    };
    assert!(verify_inclusion(&leaf, &one, &leaf), "tree_size 1");
    let zero = InclusionProof {
        tree_size: 0,
        ..one
    };
    assert!(!verify_inclusion(&leaf, &zero, &leaf), "tree_size 0");

    let tree = MerkleTree::from_leaves(hashes(7));
    let (old_root, root) = (tree.root_at(3).unwrap(), tree.root_at(7).unwrap());
    let (inc, con) = (
        tree.inclusion_proof(3, 7).unwrap(),
        tree.consistency_proof(3, 7).unwrap(),
    );
    let leaf3 = hashes(7)[3];
    assert!(
        verify_inclusion(&leaf3, &inc, &root),
        "valid inclusion 3 at 7"
    );
    assert!(
        verify_consistency(&old_root, &root, &con),
        "valid consistency 3 to 7"
    );
    for len in [66, 67, 1000] {
        let pad = |path: &[Hash]| [path, &vec![root; len - path.len()]].concat();
        let long_inc = InclusionProof {
            path: pad(&inc.path),
            ..inc.clone()
        };
        assert!(
            !verify_inclusion(&leaf3, &long_inc, &root),
            "inclusion path of {len}"
        );
        let long_con = ConsistencyProof {
            path: pad(&con.path),
            ..con.clone()
        };
        assert!(
            !verify_consistency(&old_root, &root, &long_con),
            "consistency path of {len}"
        );
    }
}
