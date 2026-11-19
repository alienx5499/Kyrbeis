//! Ledger_Adapter init and failure handling against a fake server (W6.2, W6.8, W7.4).

use crate::support::adapter::*;
use crate::support::http_server::{FakeServer, Reply};
use serde_json::json;
use witness::app::init::init;
use witness::app::port::{DigestOutcome, Port, PortError};

// proves W6.2
#[tokio::test]
async fn init_treats_table_exists_as_success_and_skips_ledger_create() {
    let tables = format!("/ledgers/{LEDGER}/tables");
    let s = start(vec![("POST", tables, Reply::error(409, "table_exists"))]);
    let id = init(&port(&s.base_url, Some(LEDGER)), Some(LEDGER))
        .await
        .unwrap();
    assert_eq!(id.0, LEDGER);
    assert!(
        s.posts().iter().all(|r| r.path != "/ledgers"),
        "ledger create skipped"
    );
    let names: Vec<_> = s
        .posts()
        .iter()
        .map(|r| r.body.clone().unwrap()["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("sessions"), json!("actions")]);
}

// proves W6.8, W7.4
#[tokio::test]
async fn failed_commit_is_err_after_one_post_and_hides_token() {
    let s = start(vec![("POST", blocks_path(), Reply::error(500, "internal"))]);
    let e = port(&s.base_url, Some(LEDGER))
        .commit_session(commit(None))
        .await
        .unwrap_err();
    assert_eq!(s.posts().len(), 1, "no partial follow-up writes");
    assert!(!format!("{e} {e:?}").contains(TOKEN));

    let s = start(vec![(
        "POST",
        blocks_path(),
        Reply::error(409, "version_conflict"),
    )]);
    let e = port(&s.base_url, Some(LEDGER))
        .commit_session(commit(Some(2)))
        .await
        .unwrap_err();
    assert_eq!(e, PortError::Conflict);

    let e = port(&FakeServer::dead_url(), Some(LEDGER))
        .commit_session(commit(None))
        .await
        .unwrap_err();
    assert_eq!(e, PortError::Unreachable);
    assert!(!format!("{e} {e:?}").contains(TOKEN));
}

// A digest that already covers the ledger's size (409 digest_exists) is a success, not an error.
#[tokio::test]
async fn digest_already_covering_is_a_typed_success() {
    let s = start(vec![(
        "POST",
        digests_path(),
        Reply::new(201, json!({"id": "d"})),
    )]);
    let issued = port(&s.base_url, Some(LEDGER)).issue_digest().await;
    assert_eq!(issued, Ok(DigestOutcome::Issued));

    let s = start(vec![(
        "POST",
        digests_path(),
        Reply::error(409, "digest_exists"),
    )]);
    let covered = port(&s.base_url, Some(LEDGER)).issue_digest().await;
    assert_eq!(covered, Ok(DigestOutcome::AlreadyCovered));

    let s = start(vec![(
        "POST",
        digests_path(),
        Reply::error(409, "other_conflict"),
    )]);
    let other = port(&s.base_url, Some(LEDGER)).issue_digest().await;
    assert_eq!(other, Err(PortError::Rejected("other_conflict".into())));
}

// The new ledger's id is used for its tables; the adapter keeps no memory of it.
#[tokio::test]
async fn init_puts_tables_in_the_ledger_it_created() {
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
    ]);
    let p = port(&s.base_url, None);
    assert_eq!(init(&p, None).await.unwrap().0, LEDGER);
    let paths: Vec<_> = s.posts().iter().map(|r| r.path.clone()).collect();
    assert_eq!(
        paths,
        vec![
            "/ledgers".to_string(),
            format!("/ledgers/{LEDGER}/tables"),
            format!("/ledgers/{LEDGER}/tables"),
        ]
    );
    // No hidden state: the unconfigured port still has no ledger after init.
    assert_eq!(
        p.read_index().await,
        Err(PortError::Rejected("no_ledger".into()))
    );
}
