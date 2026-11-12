//! Ledger_Adapter init and failure handling against a fake server (W6.2, W6.8, W7.4).

use crate::support::adapter::*;
use crate::support::http_server::{FakeServer, Reply};
use serde_json::json;
use witness::app::port::{Port, PortError};

// proves W6.2
#[tokio::test]
async fn init_treats_table_exists_as_success_and_skips_ledger_create() {
    let tables = format!("/ledgers/{LEDGER}/tables");
    let s = start(vec![("POST", tables, Reply::error(409, "table_exists"))]);
    let id = port(&s.base_url, Some(LEDGER)).init().await.unwrap();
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
