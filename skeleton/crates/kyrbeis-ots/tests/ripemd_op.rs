//! The ripemd160 operation (tag 0x03) that older Bitcoin-confirmed proofs use.
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, Node, Op};
use kyrbeis_ots::serialize::serialize;
use kyrbeis_ots::verify::verify;
use ripemd::{Digest, Ripemd160};

const MAGIC: &[u8] = b"\x00OpenTimestamps\x00\x00Proof\x00\xbf\x89\xe2\xe8\x84\xe8\x92\x94";
const BITCOIN_TAG: [u8; 8] = [0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01];

fn proof_bytes() -> Vec<u8> {
    let mut v = MAGIC.to_vec();
    v.extend_from_slice(&[0x01, 0x08]);
    v.extend_from_slice(&[7u8; 32]);
    v.push(0x03);
    v.push(0x00);
    v.extend_from_slice(&BITCOIN_TAG);
    v.extend_from_slice(&[0x01, 0x05]);
    v
}

#[test]
fn ripemd160_matches_the_published_test_vector() {
    let want = hex_bytes("8eb208f7e05d987a9b044a8e98c6b087f15a0bfc");
    assert_eq!(Ripemd160::digest(b"abc").to_vec(), want);
}

#[test]
fn tag_0x03_parses_round_trips_and_verifies_as_ripemd160() {
    let bytes = proof_bytes();
    let proof = parse(&bytes).expect("ripemd160 step parses");
    assert!(matches!(
        &proof.tree,
        Node::Step {
            op: Op::Ripemd160,
            ..
        }
    ));
    assert_eq!(serialize(&proof), bytes);
    let reached = verify(&proof, &[7u8; 32]).expect("verifies");
    assert_eq!(reached.len(), 1);
    assert_eq!(reached[0].attestation, Attestation::Bitcoin { height: 5 });
    assert_eq!(reached[0].message, Ripemd160::digest([7u8; 32]).to_vec());
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
