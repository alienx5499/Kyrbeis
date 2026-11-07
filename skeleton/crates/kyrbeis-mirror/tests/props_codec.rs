//! Codec example tests. Properties 6 and 7 are added by tasks 8.3 and 8.4.
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_mirror::codec::{decode_line, encode_line, parse_file};
use kyrbeis_mirror::error::MirrorError;

fn entry(size: u64, root: [u8; 32]) -> MirrorEntry {
    MirrorEntry {
        ledger: LedgerId::new("books".into()),
        digest_id: DigestId::new(format!("d{size}")),
        tree_size: size,
        root,
        issued_at: "2026-01-01T00:00:00Z".into(),
        ots: None,
    }
}

const ROOT_HEX: &str = "abababababababababababababababababababababababababababababababab";

fn line_with_root(root: &str) -> String {
    format!(
        r#"{{"ledger":"books","digest_id":"d1","tree_size":1,"root":"{root}","issued_at":"t"}}"#
    )
}

// proves MIR-4.1, MIR-4.2
#[test]
fn encode_has_fixed_field_order_lowercase_hex_no_ots_no_newline() {
    let mut e = entry(3, [0xab; 32]);
    e.ots = Some(vec![1, 2, 3]);
    let s = encode_line(&e);
    assert_eq!(
        s,
        format!(
            r#"{{"ledger":"books","digest_id":"d3","tree_size":3,"root":"{ROOT_HEX}","issued_at":"2026-01-01T00:00:00Z"}}"#
        )
    );
    assert!(!s.contains('\n') && !s.contains("ots"));
}

// proves MIR-4.1
#[test]
fn decode_round_trips_with_ots_none() {
    let e = entry(7, [0x0f; 32]);
    assert_eq!(decode_line(&encode_line(&e)), Ok(e));
}

// proves MIR-4.5
#[test]
fn unknown_field_is_refused() {
    let s = line_with_root(ROOT_HEX).replace("\"t\"}", "\"t\",\"ots\":\"00\"}");
    assert_eq!(decode_line(&s), Err(MirrorError::BadLine));
}

// proves MIR-4.2, MIR-4.5
#[test]
fn uppercase_hex_is_refused() {
    let s = line_with_root(&ROOT_HEX.to_uppercase());
    assert_eq!(decode_line(&s), Err(MirrorError::BadHash));
}

// proves MIR-4.2, MIR-4.5
#[test]
fn short_hex_is_refused() {
    assert_eq!(
        decode_line(&line_with_root(&ROOT_HEX[..62])),
        Err(MirrorError::BadHash)
    );
}

// proves MIR-4.5
#[test]
fn invalid_json_is_refused() {
    assert_eq!(decode_line("not json"), Err(MirrorError::BadLine));
    assert_eq!(decode_line(""), Err(MirrorError::BadLine));
}

// proves MIR-4.5
#[test]
fn parse_file_rejects_non_increasing_sizes() {
    let a = encode_line(&entry(2, [1; 32]));
    let equal = format!("{a}\n{a}\n");
    assert!(parse_file(&equal).is_err());
    let down = format!("{a}\n{}\n", encode_line(&entry(1, [2; 32])));
    assert!(parse_file(&down).is_err());
}

// proves MIR-4.4
#[test]
fn parse_file_reads_increasing_lines_and_empty_text() {
    assert_eq!(parse_file(""), Ok(vec![]));
    let text = format!(
        "{}\n{}\n",
        encode_line(&entry(1, [1; 32])),
        encode_line(&entry(5, [2; 32]))
    );
    let got = parse_file(&text).unwrap();
    assert_eq!(got, vec![entry(1, [1; 32]), entry(5, [2; 32])]);
}
