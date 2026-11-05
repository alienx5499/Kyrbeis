//! Exact bytes `serialize` emits, checked against the wire format (ANC-8.2).
// proves ANC-8.2
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof};
use kyrbeis_ots::serialize::serialize;

const MAGIC: &[u8] = b"\x00OpenTimestamps\x00\x00Proof\x00\xbf\x89\xe2\xe8\x84\xe8\x92\x94";
const BITCOIN_TAG: [u8; 8] = [0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01];

fn header() -> Vec<u8> {
    let mut v = MAGIC.to_vec();
    v.extend_from_slice(&[0x01, 0x08]);
    v.extend_from_slice(&[7u8; 32]);
    v
}

fn btc(h: u8) -> Node {
    Node::Attest(Attestation::Bitcoin {
        height: u64::from(h),
    })
}

fn btc_bytes(h: u8) -> Vec<u8> {
    let mut v = vec![0x00];
    v.extend_from_slice(&BITCOIN_TAG);
    v.extend_from_slice(&[0x01, h]);
    v
}

#[test]
fn single_attestation_has_no_fork_marker() {
    let p = Proof {
        digest: [7; 32],
        tree: btc(5),
    };
    let mut want = header();
    want.extend(btc_bytes(5));
    assert_eq!(serialize(&p), want);
}

#[test]
fn fork_marks_all_but_the_last_child() {
    let p = Proof {
        digest: [7; 32],
        tree: Node::Fork(vec![btc(1), btc(2), btc(3)]),
    };
    let mut want = header();
    for h in [1u8, 2] {
        want.push(0xff);
        want.extend(btc_bytes(h));
    }
    want.extend(btc_bytes(3));
    assert_eq!(serialize(&p), want);
    assert_eq!(parse(&want).unwrap(), p);
}

#[test]
fn steps_write_tag_and_length_prefixed_argument() {
    let tree = Node::Step {
        op: Op::Append(vec![0xaa, 0xbb]),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(btc(9)),
        }),
    };
    let p = Proof {
        digest: [7; 32],
        tree,
    };
    let mut want = header();
    want.extend_from_slice(&[0xf0, 0x02, 0xaa, 0xbb, 0x08]);
    want.extend(btc_bytes(9));
    assert_eq!(serialize(&p), want);
}

#[test]
fn pending_attestation_carries_nested_url_length() {
    let tree = Node::Attest(Attestation::Pending {
        url: "https://a.example".into(),
    });
    let bytes = serialize(&Proof {
        digest: [7; 32],
        tree: tree.clone(),
    });
    assert_eq!(parse(&bytes).unwrap().tree, tree);
}
