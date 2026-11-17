//! Which ledger id the Ledger_Adapter uses (I8.1).
use crate::http_support::Reply;
use crate::http_support::common::*;
use invoices::adapters::http_port::HttpPort;
use invoices::adapters::token::Token;
use invoices::app::port::Port;
use serde_json::json;

// proves I8.1: a configured ledger id is kept; create_ledger does not replace it
#[tokio::test]
async fn configured_ledger_id_is_kept_after_create_ledger() {
    let path = format!("/ledgers/{L}/tables");
    let srv = start(vec![
        s("POST", "/ledgers", Reply::created(json!({"id": "led-9"}))),
        s("POST", &path, Reply::created(json!({}))),
    ]);
    let p = port(&srv.base_url);
    p.create_ledger("invoice-trail-x").await.unwrap();
    p.create_table("invoices").await.unwrap();
    assert_eq!(srv.posts()[1].path, path);
}

// proves I8.1: with no configured id, tables go into the ledger just created
#[tokio::test]
async fn unconfigured_port_uses_the_ledger_it_created() {
    let srv = start(vec![
        s("POST", "/ledgers", Reply::created(json!({"id": "led-9"}))),
        s("POST", "/ledgers/led-9/tables", Reply::created(json!({}))),
    ]);
    let p = HttpPort::new(&srv.base_url, Some(Token::new(TOKEN)), None);
    p.create_ledger("invoice-trail-x").await.unwrap();
    p.create_table("invoices").await.unwrap();
    assert_eq!(srv.posts()[1].path, "/ledgers/led-9/tables");
}
