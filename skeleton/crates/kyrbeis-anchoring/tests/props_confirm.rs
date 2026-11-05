//! Property 7: confirmation implies a verified proof.
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader};
use kyrbeis_anchoring::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_anchoring::domain::upgrade::{UpgradeResult, upgrade};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof, Receipt};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_confirm.txt",
        ))),
        ..ProptestConfig::default()
    }
}

const HEIGHTS: u64 = 6;

/// One fork branch: append `salt`, hash, then attest. `None` means a pending
/// calendar attestation; `Some(h)` a Bitcoin attestation at height `h`.
fn branch() -> impl Strategy<Value = (Vec<u8>, Option<u64>)> {
    (
        prop::collection::vec(any::<u8>(), 0..8),
        prop::option::weighted(0.8, 0..HEIGHTS),
    )
}

/// Per height: 0 no header, 1 matching header, 2 header with another root.
fn header_kinds() -> impl Strategy<Value = Vec<(u8, [u8; 32], [u8; 32])>> {
    prop::collection::vec(
        (0u8..3, any::<[u8; 32]>(), any::<[u8; 32]>()),
        HEIGHTS as usize,
    )
}

fn message(root: &[u8; 32], salt: &[u8]) -> [u8; 32] {
    Sha256::digest([root.as_slice(), salt].concat()).into()
}

fn node(b: &(Vec<u8>, Option<u64>)) -> Node {
    let att = match b.1 {
        Some(height) => Attestation::Bitcoin { height },
        None => Attestation::Pending {
            url: "https://c.example".to_string(),
        },
    };
    Node::Step {
        op: Op::Append(b.0.clone()),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(Node::Attest(att)),
        }),
    }
}

proptest! {
    #![proptest_config(config())]
    // proves ANC-5.1, ANC-5.2, ANC-5.4, ANC-5.5
    // Feature: anchoring, Property 7: Confirmation implies a verified proof
    #[test]
    fn confirmation_implies_a_verified_proof(
        root in any::<[u8; 32]>(),
        branches in prop::collection::vec(branch(), 1..5),
        kinds in header_kinds(),
    ) {
        let a = request(RequestInput {
            ledger: LedgerId::new("acme".to_string()),
            digest_id: DigestId::new("d-1".to_string()),
            root,
        }, 1).0;
        let receipt = Receipt { calendar: "https://c.example".to_string(), bytes: vec![1] };
        let (a, _) = record_submission(&a, SubmissionResult { root, receipts: vec![receipt] }, 2)
            .unwrap();

        let tree = if branches.len() == 1 {
            node(&branches[0])
        } else {
            Node::Fork(branches.iter().map(node).collect())
        };
        let bytes = kyrbeis_ots::serialize::serialize(&Proof { digest: root, tree });

        // Header set: the matching root is the first branch's message at that height.
        let mut headers = BTreeMap::new();
        for (h, (kind, other, block_hash)) in kinds.iter().enumerate() {
            let h = h as u64;
            let first = branches.iter().find(|b| b.1 == Some(h)).map(|b| message(&root, &b.0));
            let merkle_root = match (kind, first) {
                (0, _) => continue,
                (1, Some(m)) => m,
                (_, Some(m)) => { let mut w = m; w[0] ^= 1; w }
                (_, None) => *other,
            };
            headers.insert(h, BlockHeader { merkle_root, block_hash: *block_hash });
        }

        // Oracle: lowest height whose header root equals a reached Bitcoin message.
        let expected = branches.iter().filter_map(|b| {
            let h = b.1?;
            let hd = headers.get(&h)?;
            (hd.merkle_root == message(&root, &b.0)).then_some((h, hd.block_hash))
        }).min_by_key(|(h, _)| *h);

        let res = UpgradeResult { root, proof_bytes: bytes.clone() };
        match upgrade(&a, res, &headers) {
            Ok((c, _)) => {
                let (eh, ebh) = expected.expect("confirmed without a matching header");
                let AnchorState::Confirmed { bitcoin_height, bitcoin_block_hash, proof_bytes } =
                    &c.state else { panic!("not confirmed") };
                prop_assert_eq!(*bitcoin_height, eh);
                prop_assert_eq!(*bitcoin_block_hash, ebh);
                prop_assert_eq!(proof_bytes, &bytes);
                // The stored bytes parse and verify from the root on their own.
                let parsed = kyrbeis_ots::parse::parse(proof_bytes).unwrap();
                let reached = kyrbeis_ots::verify::verify(&parsed, &root).unwrap();
                let hdr = headers.get(bitcoin_height).unwrap();
                let hit = reached.iter().any(|r| {
                    r.attestation == Attestation::Bitcoin { height: *bitcoin_height }
                        && r.message.as_slice() == hdr.merkle_root.as_slice()
                });
                prop_assert!(hit);
            }
            Err(e) => {
                prop_assert!(expected.is_none());
                prop_assert_eq!(e, AnchorError::HeaderRefused);
                let pending = matches!(a.state, AnchorState::Pending { .. });
                prop_assert!(pending);
            }
        }
    }
}
