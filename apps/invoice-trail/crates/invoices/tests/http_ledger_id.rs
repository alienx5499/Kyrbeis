//! Which ledger id the Ledger_Adapter uses (I8.1), and the digest reply it maps.
use crate::http_support::Reply;
use crate::http_support::common::*;
use invoices::adapters::http_port::HttpPort;
use invoices::app::business::create_business;
use invoices::app::port::{DigestOutcome, Port, PortError};
use invoices::app::token::Token;
use invoices::domain::gstin::Gstin;
use serde_json::json;

// proves I8.1: a table goes into the ledger the caller names, not the configured one
#[tokio::test]
async fn create_table_uses_the_ledger_it_is_given() {
    let srv = start(vec![s(
        "POST",
        "/ledgers/led-9/tables",
        Reply::created(json!({})),
    )]);
    port(&srv.base_url)
        .create_table("led-9", "invoices")
        .await
        .unwrap();
    assert_eq!(srv.posts()[0].path, "/ledgers/led-9/tables");
}

// proves I8.1: with no configured id, create_business puts the tables into the ledger it
// created; the adapter remembers nothing afterwards
#[tokio::test]
async fn create_business_passes_the_new_ledger_id_explicitly() {
    let srv = start(vec![
        s("POST", "/ledgers", Reply::created(json!({"id": "led-9"}))),
        s("POST", "/ledgers/led-9/tables", Reply::created(json!({}))),
    ]);
    let p = HttpPort::new(&srv.base_url, Some(Token::new(TOKEN)), None);
    let gstin = Gstin::parse("27AAAAA0000A1Z5").unwrap();
    assert_eq!(create_business(&p, &gstin).await.unwrap(), "led-9");
    let paths: Vec<String> = srv.posts().into_iter().map(|r| r.path).collect();
    assert_eq!(
        paths,
        ["/ledgers", "/ledgers/led-9/tables", "/ledgers/led-9/tables"]
    );
    assert_eq!(
        p.read(T, ID).await,
        Err(PortError::Rejected("no_ledger".into()))
    );
}

// A 409 digest_exists means a digest already covers the current size: a success.
#[tokio::test]
async fn digest_exists_is_already_covered_not_an_error() {
    let path = format!("/ledgers/{L}/digests");
    let srv = start(vec![s("POST", &path, Reply::error(409, "digest_exists"))]);
    assert_eq!(
        port(&srv.base_url).issue_digest().await,
        Ok(DigestOutcome::AlreadyCovered)
    );
    let srv = start(vec![s("POST", &path, Reply::error(409, "other_conflict"))]);
    assert_eq!(
        port(&srv.base_url).issue_digest().await,
        Err(PortError::Rejected("other_conflict".into()))
    );
}
