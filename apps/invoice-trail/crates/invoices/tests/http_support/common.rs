//! Shared constants and builders for the Ledger_Adapter tests.
use super::{FakeServer, Reply};
use invoices::adapters::http_port::HttpPort;
use invoices::adapters::token::Token;
use invoices::app::port::Write;
use serde_json::json;

pub const TOKEN: &str = "test-token-not-secret";
pub const L: &str = "led-1";
pub const T: &str = "invoices";
pub const ID: &str = "0a1b2c3d-0000-4000-8000-00000000abcd";
pub const DIGEST: &str = "dg-1";

pub fn port(base: &str) -> HttpPort {
    HttpPort::new(base, Some(Token::new(TOKEN)), Some(L))
}

pub fn doc_path() -> String {
    format!("/ledgers/{L}/documents/{T}/{ID}")
}

pub fn blocks_path() -> String {
    format!("/ledgers/{L}/blocks")
}

pub fn put(table: &str, id: &str, expected: Option<u64>) -> Write {
    Write {
        table: table.into(),
        document_id: id.into(),
        data: json!({"kind": "invoice", "status": "issued"}),
        actor: "editor-one".into(),
        reason: "fix the buyer name".into(),
        expected_version: expected,
    }
}

pub fn s(method: &'static str, path: &str, reply: Reply) -> (&'static str, String, Reply) {
    (method, path.to_string(), reply)
}

pub fn start(script: Vec<(&'static str, String, Reply)>) -> FakeServer {
    FakeServer::start(
        script
            .iter()
            .map(|(m, p, r)| (*m, p.as_str(), r.clone()))
            .collect(),
    )
}

pub fn block_ok() -> (&'static str, String, Reply) {
    s("POST", &blocks_path(), Reply::created(json!({"height": 0})))
}
