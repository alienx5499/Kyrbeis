//! Ledger_Adapter against a fake Kyrbeis HTTP server (W6.3 to W6.7).

use crate::support::adapter::*;
use crate::support::http_server::Reply;
use serde_json::{Value, json};
use witness::app::init::init;
use witness::app::port::{Port, StopCommit};
use witness::domain::UtcSeconds;

// proves W6.3, W6.4
#[tokio::test]
async fn session_start_block_has_actions_session_and_index() {
    let existing = json!({"kind": "index", "sessions": ["old-session"]});
    let s = start(vec![
        block_ok(),
        ("GET", index_path(), Reply::document(3, existing)),
    ]);
    port(&s.base_url, Some(LEDGER))
        .commit_session(commit(Some(3)))
        .await
        .unwrap();

    let posts = s.posts();
    assert_eq!(posts.len(), 1, "exactly one POST");
    assert_eq!(posts[0].path, blocks_path());
    assert_eq!(
        posts[0].authorization.as_deref(),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    let w = s.block_writes();
    assert_eq!(w.len(), 4, "two actions, session, index");
    w.iter().for_each(assert_common);
    for (i, (id, tool, path, state)) in [
        (A1, "read", json!("src/a.rs"), None),
        (A2, "write", Value::Null, Some(json!("redacted"))),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            (w[i]["table"].as_str(), w[i]["document_id"].as_str()),
            (Some("actions"), Some(id))
        );
        assert!(
            w[i].get("expected_version").is_none(),
            "action create has no expected_version"
        );
        let d = &w[i]["data"];
        assert_eq!(
            (d["kind"].as_str(), d["tool"].as_str()),
            (Some("action"), Some(tool))
        );
        assert_eq!(d["path"], path);
        assert_eq!(d.get("path_state").cloned(), state);
        assert_eq!(d["line_id"], "c".repeat(64));
        assert_eq!(
            (d["args_hash"].clone(), d["result_hash"].clone()),
            (json!("a".repeat(64)), json!("b".repeat(64)))
        );
        assert_eq!(
            (d["status"].as_str(), d["at"].as_str()),
            (Some("recorded"), Some(AT))
        );
    }
    assert_eq!(
        (w[2]["table"].as_str(), w[2]["document_id"].as_str()),
        (Some("sessions"), Some(SESSION))
    );
    assert!(w[2].get("expected_version").is_none());
    let d = &w[2]["data"];
    assert_eq!(
        (d["kind"].as_str(), d["state"].as_str()),
        (Some("session"), Some("started"))
    );
    assert_eq!(
        (d["started_at"].as_str(), d["actions"].clone()),
        (Some(AT), json!([A1, A2]))
    );
    assert_eq!(d["stopped_at"], Value::Null);
    assert_eq!(
        (w[3]["table"].as_str(), w[3]["document_id"].as_str()),
        (Some("sessions"), Some(INDEX))
    );
    assert_eq!(w[3]["expected_version"], 3);
    assert_eq!(
        w[3]["data"],
        json!({"kind": "index", "sessions": ["old-session", SESSION]})
    );
}

// proves W6.4
#[tokio::test]
async fn first_session_omits_index_expected_version() {
    let s = start(vec![block_ok()]);
    port(&s.base_url, Some(LEDGER))
        .commit_session(commit(None))
        .await
        .unwrap();
    let w = s.block_writes();
    assert_eq!(w.len(), 4);
    assert!(
        w[3].get("expected_version").is_none(),
        "index create has no expected_version"
    );
    assert_eq!(
        w[3]["data"],
        json!({"kind": "index", "sessions": [SESSION]})
    );
}

// proves W6.5
#[tokio::test]
async fn stop_writes_new_session_revision() {
    let sess = format!("/ledgers/{LEDGER}/documents/sessions/{SESSION}");
    let s = start(vec![
        block_ok(),
        (
            "GET",
            sess,
            Reply::document(4, session_data("started", Value::Null)),
        ),
    ]);
    let stop = StopCommit {
        session_id: SESSION.to_string(),
        expected_version: 4,
        stopped_at: UtcSeconds::parse("2026-01-02T04:00:00Z").unwrap(),
    };
    port(&s.base_url, Some(LEDGER))
        .commit_stop(stop)
        .await
        .unwrap();

    let posts = s.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].authorization.as_deref(),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    let w = s.block_writes();
    assert_eq!(w.len(), 1);
    assert_common(&w[0]);
    assert_eq!(
        (w[0]["table"].as_str(), w[0]["document_id"].as_str()),
        (Some("sessions"), Some(SESSION))
    );
    assert_eq!(w[0]["expected_version"], 4);
    let d = &w[0]["data"];
    assert_eq!(d["state"], "stopped");
    assert_eq!(d["stopped_at"], "2026-01-02T04:00:00Z");
    assert_eq!(
        (d["started_at"].as_str(), d["actions"].clone()),
        (Some(AT), json!([A1, A2]))
    );
}

// proves W6.6, W6.7
#[tokio::test]
async fn adapter_uses_only_five_routes() {
    let sess = format!("/ledgers/{LEDGER}/documents/sessions/{SESSION}");
    let s = start(vec![
        (
            "POST",
            "/ledgers".into(),
            Reply::new(201, json!({"id": LEDGER})),
        ),
        (
            "POST",
            format!("/ledgers/{LEDGER}/tables"),
            Reply::new(201, json!({"id": "t"})),
        ),
        block_ok(),
        (
            "GET",
            sess,
            Reply::document(1, session_data("started", Value::Null)),
        ),
        ("POST", digests_path(), Reply::new(201, json!({"id": "d"}))),
    ]);
    // init creates the ledger; later calls use a port configured with its id, as main does.
    assert_eq!(
        init(&port(&s.base_url, None), None).await.unwrap().0,
        LEDGER
    );
    let p = port(&s.base_url, Some(LEDGER));
    assert!(!p.has_action(A1).await.unwrap());
    assert!(p.read_index().await.unwrap().is_none());
    assert!(p.read_session(SESSION).await.unwrap().is_some());
    p.commit_session(commit(None)).await.unwrap();
    let stop = StopCommit {
        session_id: SESSION.into(),
        expected_version: 1,
        stopped_at: UtcSeconds::parse(AT).unwrap(),
    };
    p.commit_stop(stop).await.unwrap();
    p.issue_digest().await.unwrap();
    assert!(s.posts().iter().any(|r| r.path == digests_path()));

    let allowed_get = [format!("/ledgers/{LEDGER}/documents/")];
    for r in s.requests() {
        let ok = match r.method.as_str() {
            "POST" => [
                "/ledgers".to_string(),
                format!("/ledgers/{LEDGER}/tables"),
                blocks_path(),
                digests_path(),
            ]
            .contains(&r.path),
            "GET" => {
                allowed_get.iter().any(|a| r.path.starts_with(a)) && r.path.split('/').count() == 6
            }
            _ => false,
        };
        assert!(ok, "route not allowed: {} {}", r.method, r.path);
        let has = r.authorization.is_some();
        assert_eq!(
            has,
            r.method == "POST",
            "bearer on writes only: {} {}",
            r.method,
            r.path
        );
    }
}

// proves W6.6
#[tokio::test]
async fn no_delete_op_sent() {
    let sess = format!("/ledgers/{LEDGER}/documents/sessions/{SESSION}");
    let s = start(vec![
        block_ok(),
        (
            "GET",
            sess,
            Reply::document(1, session_data("started", Value::Null)),
        ),
    ]);
    let p = port(&s.base_url, Some(LEDGER));
    p.commit_session(commit(Some(1))).await.unwrap();
    let stop = StopCommit {
        session_id: SESSION.into(),
        expected_version: 1,
        stopped_at: UtcSeconds::parse(AT).unwrap(),
    };
    p.commit_stop(stop).await.unwrap();
    let w = s.block_writes();
    assert_eq!(w.len(), 5);
    assert!(w.iter().all(|x| x["op"] == "put"), "only put ops: {w:?}");
    assert!(s.requests().iter().all(|r| r.method != "DELETE"));
}
