//! Typed parse errors and limits for the OTS parser.
// proves ANC-8.3, ANC-8.4, ANC-16.3
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::limits::{MAX_ARG_LEN, MAX_DEPTH, MAX_OPS, MAX_TOTAL_SIZE};
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, Node, Op};
use kyrbeis_ots::varint::{read_varuint, write_varuint};

const MAGIC: &[u8] = b"\x00OpenTimestamps\x00\x00Proof\x00\xbf\x89\xe2\xe8\x84\xe8\x92\x94";
const BITCOIN_TAG: [u8; 8] = [0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01];

fn header() -> Vec<u8> {
    let mut v = MAGIC.to_vec();
    v.push(0x01); // version
    v.push(0x08); // sha256 file digest type
    v.extend_from_slice(&[7u8; 32]);
    v
}

fn bitcoin_leaf(height: u64) -> Vec<u8> {
    let mut payload = Vec::new();
    write_varuint(&mut payload, height);
    let mut v = vec![0x00];
    v.extend_from_slice(&BITCOIN_TAG);
    write_varuint(&mut v, payload.len() as u64);
    v.extend_from_slice(&payload);
    v
}

fn with_tree(tree: &[u8]) -> Vec<u8> {
    let mut v = header();
    v.extend_from_slice(tree);
    v
}

#[test]
fn minimal_valid_proof_parses() {
    let p = parse(&with_tree(&bitcoin_leaf(1234))).expect("valid");
    assert_eq!(p.digest, [7u8; 32]);
    assert_eq!(p.tree, Node::Attest(Attestation::Bitcoin { height: 1234 }));
}

#[test]
fn append_then_sha256_then_leaf_parses() {
    let mut t = vec![0xf0, 0x02, 0xaa, 0xbb, 0x08];
    t.extend(bitcoin_leaf(5));
    let p = parse(&with_tree(&t)).expect("valid");
    let Node::Step { op, next } = p.tree else {
        panic!("step")
    };
    assert_eq!(op, Op::Append(vec![0xaa, 0xbb]));
    assert!(matches!(*next, Node::Step { op: Op::Sha256, .. }));
}

#[test]
fn fork_parses_into_children() {
    let mut t = vec![0xff];
    t.extend(bitcoin_leaf(1));
    t.extend(bitcoin_leaf(2));
    let p = parse(&with_tree(&t)).expect("valid");
    let Node::Fork(kids) = p.tree else {
        panic!("fork")
    };
    assert_eq!(kids.len(), 2);
}

#[test]
fn empty_input_is_truncated_or_bad_header() {
    assert!(matches!(
        parse(&[]),
        Err(OtsError::BadHeader | OtsError::Truncated)
    ));
}

#[test]
fn bad_magic_is_bad_header() {
    let mut b = with_tree(&bitcoin_leaf(1));
    b[3] ^= 0xff;
    assert_eq!(parse(&b), Err(OtsError::BadHeader));
}

#[test]
fn unsupported_version_is_rejected() {
    let mut b = with_tree(&bitcoin_leaf(1));
    b[MAGIC.len()] = 2;
    assert_eq!(parse(&b), Err(OtsError::BadVersion));
}

#[test]
fn non_sha256_digest_type_is_rejected() {
    let mut b = with_tree(&bitcoin_leaf(1));
    b[MAGIC.len() + 1] = 0x03;
    assert_eq!(parse(&b), Err(OtsError::BadDigestType));
}

#[test]
fn unknown_op_is_rejected() {
    assert_eq!(parse(&with_tree(&[0x42])), Err(OtsError::UnknownOp));
}

#[test]
fn unknown_attestation_tag_is_rejected() {
    let mut t = vec![0x00];
    t.extend_from_slice(&[9u8; 8]);
    t.push(0x00);
    assert_eq!(parse(&with_tree(&t)), Err(OtsError::UnknownAttestation));
}

#[test]
fn every_strict_prefix_is_an_error() {
    let full = with_tree(&bitcoin_leaf(1234));
    for n in 0..full.len() {
        assert!(parse(&full[..n]).is_err(), "prefix {n} parsed");
    }
}

#[test]
fn truncated_argument_is_truncated() {
    let t = [0xf0, 0x05, 0x01, 0x02];
    assert_eq!(parse(&with_tree(&t)), Err(OtsError::Truncated));
}

#[test]
fn trailing_bytes_are_rejected() {
    let mut b = with_tree(&bitcoin_leaf(1));
    b.push(0x00);
    assert_eq!(parse(&b), Err(OtsError::TrailingBytes));
}

#[test]
fn total_size_limit_is_enforced() {
    let b = vec![0u8; MAX_TOTAL_SIZE + 1];
    assert_eq!(parse(&b), Err(OtsError::TooLarge));
}

#[test]
fn argument_length_limit_is_enforced() {
    let mut t = vec![0xf0];
    write_varuint(&mut t, MAX_ARG_LEN as u64 + 1);
    t.extend(vec![0u8; MAX_ARG_LEN + 1]);
    t.extend(bitcoin_leaf(1));
    assert_eq!(parse(&with_tree(&t)), Err(OtsError::ArgTooLong));
}

#[test]
fn argument_at_the_limit_is_accepted() {
    let mut t = vec![0xf0];
    write_varuint(&mut t, MAX_ARG_LEN as u64);
    t.extend(vec![0u8; MAX_ARG_LEN]);
    t.extend(bitcoin_leaf(1));
    assert!(parse(&with_tree(&t)).is_ok());
}

#[test]
fn operation_count_limit_is_enforced() {
    // A flat run of fork children keeps depth low while the count grows.
    let mut tree = Vec::new();
    for _ in 0..=MAX_OPS {
        tree.push(0xff);
        tree.extend(bitcoin_leaf(1));
    }
    tree.extend(bitcoin_leaf(1));
    assert_eq!(parse(&with_tree(&tree)), Err(OtsError::TooManyOps));
}

#[test]
fn tree_depth_limit_is_enforced() {
    let mut t = vec![0x08u8; MAX_DEPTH + 1];
    t.extend(bitcoin_leaf(1));
    assert_eq!(parse(&with_tree(&t)), Err(OtsError::TooDeep));
}

#[test]
fn varuint_round_trips_and_rejects_bad_input() {
    for n in [0u64, 1, 127, 128, 300, u32::MAX as u64, u64::MAX] {
        let mut v = Vec::new();
        write_varuint(&mut v, n);
        let mut pos = 0;
        assert_eq!(read_varuint(&v, &mut pos), Ok(n));
        assert_eq!(pos, v.len());
    }
    let mut pos = 0;
    assert_eq!(read_varuint(&[0x80], &mut pos), Err(OtsError::Truncated));
    let mut pos = 0;
    assert_eq!(
        read_varuint(&[0xff; 11], &mut pos),
        Err(OtsError::BadVarint)
    );
}

#[test]
fn error_text_is_fixed() {
    assert_eq!(OtsError::Truncated.to_string(), "ots: input ends early");
    assert_eq!(OtsError::BadHeader.to_string(), "ots: bad header");
}

#[test]
fn garbage_after_header_never_panics() {
    for b in 0u8..=255 {
        let _ = parse(&with_tree(&[b, b, b]));
    }
}
