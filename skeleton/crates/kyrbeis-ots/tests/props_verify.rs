//! Property tests for `verify` (ANC-9.1, ANC-9.2).
// proves ANC-9.1, ANC-9.2
// Feature: anchoring, Property 3: Verification follows the operations
#[path = "common/gen.rs"]
mod proof_gen;
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::proof::{Attestation, Node, Op, Reached};
use kyrbeis_ots::verify::verify;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_verify.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// Independent oracle: fold the operations over bytes with an explicit stack.
fn oracle(tree: &Node, start: &[u8]) -> Vec<Reached> {
    let mut out = Vec::new();
    let mut stack: Vec<(&Node, Vec<u8>)> = vec![(tree, start.to_vec())];
    while let Some((node, msg)) = stack.pop() {
        match node {
            Node::Attest(a) => out.push(Reached {
                attestation: a.clone(),
                message: msg,
            }),
            Node::Step { op, next } => {
                let m = match op {
                    Op::Sha256 => Sha256::digest(&msg).to_vec(),
                    Op::Ripemd160 => Ripemd160::digest(&msg).to_vec(),
                    Op::Append(x) => [msg.as_slice(), x].concat(),
                    Op::Prepend(x) => [x.as_slice(), msg.as_slice()].concat(),
                };
                stack.push((next, m));
            }
            Node::Fork(kids) => {
                for k in kids.iter().rev() {
                    stack.push((k, msg.clone()));
                }
            }
        }
    }
    out
}

fn count_leaves(n: &Node) -> usize {
    match n {
        Node::Attest(_) => 1,
        Node::Step { next, .. } => count_leaves(next),
        Node::Fork(k) => k.iter().map(count_leaves).sum(),
    }
}

proptest! {
    #![proptest_config(config())]

    // proves ANC-9.1
    #[test]
    fn verify_matches_independent_fold(p in proof_gen::proof()) {
        let reached = verify(&p, &p.digest).unwrap();
        prop_assert_eq!(reached.len(), count_leaves(&p.tree));
        prop_assert_eq!(reached, oracle(&p.tree, &p.digest));
    }

    // proves ANC-9.2
    #[test]
    fn verify_rejects_any_other_root(p in proof_gen::proof(), root in any::<[u8; 32]>()) {
        prop_assume!(root != p.digest);
        prop_assert_eq!(verify(&p, &root), Err(OtsError::RootMismatch));
    }
}

#[test]
fn single_attestation_message_is_the_root() {
    let p = kyrbeis_ots::proof::Proof {
        digest: [7u8; 32],
        tree: Node::Attest(Attestation::Pending { url: "u".into() }),
    };
    let r = verify(&p, &[7u8; 32]).unwrap();
    assert_eq!(r[0].message, vec![7u8; 32]);
}
