// proves API-2.3, API-2.5, API-2.6: domain values map to JSON with lowercase
// hex hashes, superseded flags and named findings.
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_api::json::anchor::anchor_json;
use kyrbeis_api::json::digest::digest_json;
use kyrbeis_api::json::hex;
use kyrbeis_api::json::proof::{consistency_json, inclusion_json};
use kyrbeis_api::json::report::report_json;
use kyrbeis_api::json::revision::history_json;
use kyrbeis_ledger::domain::journal::{
    Digest, DigestId, DocumentId, LedgerId, RevisionRecord, RevisionSeq, TableName, Version,
};
use kyrbeis_ledger::{ConsistencyProof, InclusionProof};
use kyrbeis_verification::domain::{IncompleteCheck, IncompleteReason, Report, TamperFinding};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn record(seq: u64, version: u64, bytes: &[u8]) -> RevisionRecord {
    RevisionRecord {
        seq: RevisionSeq(seq),
        table: TableName::new("invoices").unwrap(),
        document_id: DocumentId::new("11111111-1111-4111-8111-111111111111").unwrap(),
        version: Version(version),
        canonical_bytes: bytes.to_vec(),
        leaf_hash: [0xab; 32],
        deleted: false,
    }
}

#[test]
fn hex_is_lowercase_and_padded() {
    assert_eq!(hex(&[0x00, 0x0f, 0xa0, 0xff]), "000fa0ff");
    assert_eq!(hex(&[]), "");
}

#[test]
fn history_marks_all_but_the_last_revision_superseded() {
    let rows = vec![
        record(0, 0, br#"{"a":1}"#),
        record(3, 1, br#"{"a":2}"#),
        record(5, 2, b"not json"),
    ];
    let v = serde_json::to_value(history_json(&rows)).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 3);
    assert_eq!(arr[0]["superseded"], json!(true));
    assert_eq!(arr[1]["superseded"], json!(true));
    assert_eq!(arr[2]["superseded"], json!(false));
    assert_eq!(arr[1]["seq"], json!(3));
    assert_eq!(arr[1]["version"], json!(1));
    assert_eq!(arr[0]["table"], json!("invoices"));
    assert_eq!(arr[0]["leaf_hash"], json!("ab".repeat(32)));
    assert_eq!(arr[0]["canonical"], json!({"a": 1}));
    assert_eq!(arr[2]["canonical"], Value::Null);
}

#[test]
fn digest_maps_with_hex_root() {
    let d = Digest {
        tip_seq: RevisionSeq(4),
        tree_size: 5,
        root: [1; 32],
        issued_at: "2026-01-01T00:00:00Z".into(),
    };
    let v = serde_json::to_value(digest_json(&DigestId::new("d-1".into()), &d)).unwrap();
    assert_eq!(
        v,
        json!({"id": "d-1", "tip_seq": 4, "tree_size": 5, "root": "01".repeat(32), "issued_at": "2026-01-01T00:00:00Z"})
    );
}

#[test]
fn proofs_map_with_hex_paths() {
    let p = InclusionProof {
        leaf_index: 1,
        tree_size: 4,
        path: vec![[2; 32], [3; 32]],
    };
    let v = serde_json::to_value(inclusion_json(&p, &[9; 32])).unwrap();
    assert_eq!(v["leaf_index"], json!(1));
    assert_eq!(v["tree_size"], json!(4));
    assert_eq!(v["leaf_hash"], json!("09".repeat(32)));
    assert_eq!(v["path"], json!(["02".repeat(32), "03".repeat(32)]));
    let c = ConsistencyProof {
        old_size: 2,
        new_size: 5,
        path: vec![[4; 32]],
    };
    let v = serde_json::to_value(consistency_json(&c)).unwrap();
    assert_eq!(
        v,
        json!({"old_size": 2, "new_size": 5, "path": ["04".repeat(32)]})
    );
}

fn anchor(state: AnchorState) -> Anchor {
    Anchor {
        digest_id: DigestId::new("d-1".into()),
        ledger: LedgerId::new("l-1".into()),
        root: [5; 32],
        state,
        version: 3,
        attempts: 2,
        requested_at: 10,
        submitted_at: Some(20),
        last_error: Some("https://secret.example/path".into()),
    }
}

#[test]
fn anchor_states_map_and_free_text_errors_stay_out() {
    let pending = serde_json::to_value(anchor_json(&anchor(AnchorState::Pending {
        receipts: vec![],
    })))
    .unwrap();
    assert_eq!(pending["state"], json!("pending"));
    assert_eq!(pending["root"], json!("05".repeat(32)));
    assert_eq!(pending["ledger"], json!("l-1"));
    assert!(pending.get("bitcoin_height").is_none() || pending["bitcoin_height"].is_null());
    let confirmed = serde_json::to_value(anchor_json(&anchor(AnchorState::Confirmed {
        bitcoin_height: 900_000,
        bitcoin_block_hash: [6; 32],
        proof_bytes: vec![0xde, 0xad],
    })))
    .unwrap();
    assert_eq!(confirmed["state"], json!("confirmed"));
    assert_eq!(confirmed["bitcoin_height"], json!(900_000));
    assert_eq!(confirmed["bitcoin_block_hash"], json!("06".repeat(32)));
    assert_eq!(confirmed["proof_hex"], json!("dead"));
    let requested = serde_json::to_value(anchor_json(&anchor(AnchorState::Requested))).unwrap();
    assert_eq!(requested["state"], json!("requested"));
    let failed = serde_json::to_value(anchor_json(&anchor(AnchorState::Failed {
        reason: "http://x/y".into(),
    })))
    .unwrap();
    assert_eq!(failed["state"], json!("failed"));
    for v in [&pending, &confirmed, &requested, &failed] {
        assert!(!v.to_string().contains("secret.example"));
        assert!(!v.to_string().contains("http://x"));
    }
}

#[test]
fn report_names_the_altered_revision() {
    let finding = TamperFinding::RevisionAltered {
        seq: RevisionSeq(7),
        table: TableName::new("invoices").unwrap(),
        document_id: DocumentId::new("11111111-1111-4111-8111-111111111111").unwrap(),
        version: Version(2),
        expected_leaf: [1; 32],
        actual_leaf: [2; 32],
    };
    let incomplete = IncompleteCheck {
        digest_id: DigestId::new("d-9".into()),
        bitcoin_height: 5,
        reason: IncompleteReason::HeadersDisagree,
    };
    let report = Report::new(vec![finding], vec![incomplete], true, &BTreeMap::new());
    let v = serde_json::to_value(report_json(&report)).unwrap();
    assert_eq!(v["clean"], json!(false));
    assert_eq!(v["complete"], json!(false));
    assert_eq!(v["truncated"], json!(true));
    let f = &v["findings"][0];
    assert_eq!(f["kind"], json!("revision_altered"));
    assert_eq!(f["seq"], json!(7));
    assert_eq!(f["table"], json!("invoices"));
    assert_eq!(
        f["document_id"],
        json!("11111111-1111-4111-8111-111111111111")
    );
    assert_eq!(f["version"], json!(2));
    assert_eq!(v["incomplete"][0]["digest_id"], json!("d-9"));
    assert_eq!(v["incomplete"][0]["reason"], json!("headers_disagree"));
}

#[test]
fn every_finding_kind_has_a_name_and_an_empty_report_is_clean() {
    let d = DigestId::new("d".into());
    let all = [
        TamperFinding::RevisionMissing {
            seq: RevisionSeq(1),
        },
        TamperFinding::RevisionInjected {
            seq: RevisionSeq(2),
        },
        TamperFinding::DigestMismatch {
            digest_id: d.clone(),
            expected_root: [1; 32],
            actual_root: [2; 32],
        },
        TamperFinding::DigestMissing { tree_size: 3 },
        TamperFinding::TipRegressed {
            mirrored_size: 9,
            stored_size: 4,
        },
        TamperFinding::AnchorMismatch {
            digest_id: d.clone(),
            bitcoin_height: 8,
        },
        TamperFinding::AnchorMissing { digest_id: d },
    ];
    let kinds: Vec<String> = all
        .iter()
        .map(|f| {
            let r = Report {
                findings: vec![f.clone()],
                incomplete: vec![],
                truncated: false,
            };
            let v = serde_json::to_value(report_json(&r)).unwrap();
            v["findings"][0]["kind"].as_str().unwrap().to_string()
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "revision_missing",
            "revision_injected",
            "digest_mismatch",
            "digest_missing",
            "tip_regressed",
            "anchor_mismatch",
            "anchor_missing"
        ]
    );
    let clean = serde_json::to_value(report_json(&Report::default())).unwrap();
    assert_eq!(clean["clean"], json!(true));
    assert_eq!(clean["complete"], json!(true));
    assert_eq!(clean["findings"], json!([]));
}
