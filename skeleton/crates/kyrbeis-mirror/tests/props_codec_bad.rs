//! Property 7: bad lines are refused and decoding never panics.
use kyrbeis_mirror::codec::{decode_line, encode_line};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_codec_bad.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn line_with_root(root: &str) -> String {
    format!(
        r#"{{"ledger":"books","digest_id":"d1","tree_size":1,"root":"{root}","issued_at":"t"}}"#
    )
}

// Roots that are not 64 lowercase hex characters.
fn bad_root() -> impl Strategy<Value = String> {
    prop_oneof![
        // wrong length, otherwise lowercase hex
        "[0-9a-f]{0,63}",
        "[0-9a-f]{65,100}",
        // right length with at least one uppercase hex letter
        ("[0-9a-f]{0,63}", "[A-F]", "[0-9a-f]{0,63}").prop_filter_map(
            "need exactly 64 chars",
            |(a, u, b)| {
                let s = format!("{a}{u}{b}");
                (s.len() == 64).then_some(s)
            }
        ),
        // right length with at least one non-hex character
        ("[0-9a-f]{0,63}", "[g-z_ -]", "[0-9a-f]{0,63}").prop_filter_map(
            "need exactly 64 chars",
            |(a, c, b)| {
                let s = format!("{a}{c}{b}");
                (s.len() == 64).then_some(s)
            }
        ),
    ]
}

proptest! {
    #![proptest_config(config())]

    // Feature: headers-and-mirror, Property 7
    // proves MIR-4.5
    #[test]
    fn arbitrary_text_never_panics_and_ok_has_lowercase_hex_root(s in any::<String>()) {
        if let Ok(e) = decode_line(&s) {
            let v: serde_json::Value = serde_json::from_str(&encode_line(&e)).unwrap();
            let root = v["root"].as_str().unwrap();
            prop_assert_eq!(root.len(), 64);
            prop_assert!(root.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')));
            prop_assert_eq!(decode_line(&encode_line(&e)), Ok(e));
        }
    }

    // Feature: headers-and-mirror, Property 7
    // proves MIR-4.5
    #[test]
    fn json_like_text_never_panics(s in "[{}\\[\\]\":,a-z0-9 ]{0,120}") {
        let _ = decode_line(&s);
    }

    // Feature: headers-and-mirror, Property 7
    // proves MIR-4.5
    #[test]
    fn well_shaped_line_with_bad_root_is_refused(root in bad_root()) {
        prop_assert!(decode_line(&line_with_root(&root)).is_err());
    }
}
