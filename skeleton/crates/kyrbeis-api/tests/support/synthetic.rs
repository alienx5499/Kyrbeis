//! A hand-built OpenTimestamps proof: root, append a salt, sha256, Bitcoin leaf.
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof, Receipt};
use sha2::{Digest as _, Sha256};

pub const HEIGHT: u64 = 800_000;

/// The serialized proof for `root` and the Merkle root it folds to.
pub fn proof_for(root: [u8; 32]) -> (Vec<u8>, [u8; 32]) {
    let salt = b"salt".to_vec();
    let folded: [u8; 32] = Sha256::digest([root.as_slice(), salt.as_slice()].concat()).into();
    let tree = Node::Step {
        op: Op::Append(salt),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(Node::Attest(Attestation::Bitcoin { height: HEIGHT })),
        }),
    };
    (
        kyrbeis_ots::serialize::serialize(&Proof { digest: root, tree }),
        folded,
    )
}

pub fn header(merkle_root: [u8; 32]) -> BlockHeader {
    BlockHeader {
        merkle_root,
        block_hash: [9u8; 32],
    }
}

pub fn receipts() -> Vec<Receipt> {
    vec![Receipt {
        calendar: "https://cal.example".to_string(),
        bytes: vec![1, 2, 3],
    }]
}
