//! Domain value types and Line parsing: W1.1-W1.7, W3.1-W3.4.

use sha2::{Digest, Sha256};
use witness::adapters::line_json::parse_line;
use witness::domain::{AgentAction, Hash64, PathField, Status, UtcSeconds};

const GOOD: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const GOOD2: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
const AT: &str = "2026-10-31T23:59:59Z";

fn sha_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn line_json(path: Option<&str>, input: &str, output: &str, at: &str) -> String {
    let mut v = serde_json::json!({
        "tool": "fs_write",
        "input_sha256": input,
        "output_sha256": output,
        "at": at,
    });
    if let Some(p) = path {
        v["path"] = serde_json::Value::String(p.to_string());
    }
    v.to_string()
}

fn action_of(json: &str) -> AgentAction {
    parse_line(json).expect("valid line").into_action()
}

// proves W1.2, W1.3
#[test]
fn hash64_rejects_non_lowercase_hex_and_wrong_length() {
    assert_eq!(Hash64::parse(GOOD).unwrap().as_str(), GOOD);

    let upper = GOOD.to_uppercase();
    let bad_char = format!("{}g", &GOOD[..63]);
    let too_short = &GOOD[..63];
    let too_long = format!("{GOOD}0");
    let with_space = format!("{} ", &GOOD[..63]);
    for bad in [
        "",
        upper.as_str(),
        bad_char.as_str(),
        too_short,
        too_long.as_str(),
        with_space.as_str(),
        "not a hash",
    ] {
        assert!(Hash64::parse(bad).is_err(), "accepted {bad:?}");
    }
}

// proves W1.4, W1.5
#[test]
fn at_requires_utc_seconds_z() {
    assert_eq!(UtcSeconds::parse(AT).unwrap().as_str(), AT);

    for bad in [
        "",
        "2026-10-31T23:59:59",
        "2026-10-31T23:59:59.123Z",
        "2026-10-31T23:59:59+00:00",
        "2026-10-31T23:59:59+05:30",
        "2026-10-31 23:59:59Z",
        "2026-10-31T23:59Z",
        "2026-10-31T23:59:59z",
        "2026-13-31T23:59:59Z",
        "2026-10-31T24:00:00Z",
        "not a time",
    ] {
        assert!(UtcSeconds::parse(bad).is_err(), "accepted {bad:?}");
    }

    let err = parse_line(&line_json(
        Some("src/a.rs"),
        GOOD,
        GOOD2,
        "2026-10-31T23:59:59+00:00",
    ))
    .expect_err("offset time must be rejected");
    assert_eq!(err.field(), "at");
}

// proves W1.7
#[test]
fn missing_path_is_no_file_and_marker_is_redacted() {
    let none = action_of(&line_json(None, GOOD, GOOD2, AT));
    assert_eq!(none.path, PathField::NoFile);

    let marked = action_of(&line_json(Some("[redacted]"), GOOD, GOOD2, AT));
    assert_eq!(marked.path, PathField::Redacted);

    let kept = action_of(&line_json(Some("src/lib.rs"), GOOD, GOOD2, AT));
    assert_eq!(kept.path, PathField::Repo("src/lib.rs".to_string()));
}

// proves W1.1, W1.6
#[test]
fn status_is_recorded() {
    let a = action_of(&line_json(Some("src/lib.rs"), GOOD, GOOD2, AT));
    assert_eq!(a.status, Status::Recorded);
    assert_eq!(a.tool, "fs_write");
    assert_eq!(a.args_hash.as_str(), GOOD);
    assert_eq!(a.result_hash.as_str(), GOOD2);
    assert_eq!(a.at.as_str(), AT);
}

// proves W1.3, W3.1, W3.4
#[test]
fn invalid_hash_field_rejected_nothing_stored() {
    let raw = "my raw tool arguments";
    let upper = GOOD.to_uppercase();

    for bad in [raw, "", &GOOD[..63], upper.as_str()] {
        let e = parse_line(&line_json(Some("src/a.rs"), bad, GOOD2, AT))
            .expect_err("bad input hash must be rejected");
        assert_eq!(e.field(), "args_hash");
        assert!(
            !format!("{e:?} {e}").contains(raw),
            "error echoes the value"
        );

        let e = parse_line(&line_json(Some("src/a.rs"), GOOD, bad, AT))
            .expect_err("bad output hash must be rejected");
        assert_eq!(e.field(), "result_hash");
        assert!(
            !format!("{e:?} {e}").contains(raw),
            "error echoes the value"
        );
    }
}

// proves W3.2, W3.3
#[test]
fn raw_args_never_stored() {
    let raw_args = "SECRET-ARGS: rm -rf /tmp/zebra_quartz";
    let raw_result = "RESULT-BODY: top_secret_output_xyzzy";
    let json = line_json(
        Some("src/lib.rs"),
        &sha_hex(raw_args),
        &sha_hex(raw_result),
        AT,
    );
    let a = action_of(&json);

    let fields = [
        a.tool.clone(),
        match &a.path {
            PathField::Repo(p) => p.clone(),
            other => format!("{other:?}"),
        },
        a.args_hash.as_str().to_string(),
        a.result_hash.as_str().to_string(),
        a.at.as_str().to_string(),
    ];
    for raw in [raw_args, raw_result] {
        let chars: Vec<char> = raw.chars().collect();
        for w in chars.windows(4) {
            let s: String = w.iter().collect();
            for f in &fields {
                assert!(!f.contains(&s), "field {f:?} contains raw substring {s:?}");
            }
        }
    }
}
