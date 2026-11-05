//! Property 6: a Confirmed anchor accepts no further command.
use kyrbeis_anchoring::domain::anchor::Anchor;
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
            "tests/regressions/props_terminal.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One command of the sequence, with generated inputs.
#[derive(Debug, Clone)]
enum Cmd {
    Submit {
        right_root: bool,
        receipts: u8,
    },
    Upgrade {
        right_root: bool,
        salt: Vec<u8>,
        height: u64,
        header_matches: bool,
    },
}

fn cmd() -> impl Strategy<Value = Cmd> {
    prop_oneof![
        (any::<bool>(), 0u8..3).prop_map(|(right_root, receipts)| Cmd::Submit {
            right_root,
            receipts
        }),
        (
            any::<bool>(),
            prop::collection::vec(any::<u8>(), 0..8),
            0u64..1_000_000,
            any::<bool>()
        )
            .prop_map(|(right_root, salt, height, header_matches)| Cmd::Upgrade {
                right_root,
                salt,
                height,
                header_matches
            }),
    ]
}

/// Apply a command; `Some(next)` when it succeeded, `None` when it was rejected.
fn apply(a: &Anchor, c: &Cmd, root: [u8; 32]) -> Option<Anchor> {
    let other = [root[0].wrapping_add(1); 32];
    match c {
        Cmd::Submit {
            right_root,
            receipts,
        } => {
            let receipts = (0..*receipts)
                .map(|i| Receipt {
                    calendar: "https://c.example".to_string(),
                    bytes: vec![i],
                })
                .collect();
            let r = SubmissionResult {
                root: if *right_root { root } else { other },
                receipts,
            };
            record_submission(a, r, 2).ok().map(|x| x.0)
        }
        Cmd::Upgrade {
            right_root,
            salt,
            height,
            header_matches,
        } => {
            let folded: [u8; 32] = Sha256::digest([root.as_slice(), salt].concat()).into();
            let tree = Node::Step {
                op: Op::Append(salt.clone()),
                next: Box::new(Node::Step {
                    op: Op::Sha256,
                    next: Box::new(Node::Attest(Attestation::Bitcoin { height: *height })),
                }),
            };
            let proof_bytes = kyrbeis_ots::serialize::serialize(&Proof { digest: root, tree });
            let merkle_root = if *header_matches { folded } else { [0u8; 32] };
            let headers = BTreeMap::from([(
                *height,
                BlockHeader {
                    merkle_root,
                    block_hash: [9u8; 32],
                },
            )]);
            let res = UpgradeResult {
                root: if *right_root { root } else { other },
                proof_bytes,
            };
            upgrade(a, res, &headers).ok().map(|x| x.0)
        }
    }
}

proptest! {
    #![proptest_config(config())]
    // proves ANC-4.1, ANC-4.2
    // Feature: anchoring, Property 6: Confirmed is terminal
    #[test]
    fn confirmed_is_terminal(
        root in any::<[u8; 32]>(),
        cmds in prop::collection::vec(cmd(), 1..24),
    ) {
        let mut a = request(RequestInput {
            ledger: LedgerId::new("acme".to_string()),
            digest_id: DigestId::new("d-1".to_string()),
            root,
        }, 1).0;
        let mut at_confirmation: Option<Anchor> = None;
        for c in &cmds {
            match (&at_confirmation, apply(&a, c, root)) {
                (Some(_), Some(_)) => prop_assert!(false, "command accepted after confirmation"),
                (Some(_), None) => {}
                (None, Some(next)) => {
                    a = next;
                    if matches!(a.state, AnchorState::Confirmed { .. }) {
                        at_confirmation = Some(a.clone());
                    }
                }
                (None, None) => {}
            }
            if let Some(snap) = &at_confirmation {
                prop_assert_eq!(&a, snap);
            }
        }
    }
}
