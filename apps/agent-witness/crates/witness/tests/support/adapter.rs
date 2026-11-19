//! Shared helpers for the Ledger_Adapter tests.
use super::http_server::{FakeServer, Reply};
use serde_json::{Value, json};
use witness::adapters::http_port::HttpPort;
use witness::app::config::Secret;
use witness::app::port::{ActionRecord, SessionCommit};
use witness::domain::{AgentAction, Hash64, PathField, Status, UtcSeconds};

pub const LEDGER: &str = "11111111-1111-1111-1111-111111111111";
pub const TOKEN: &str = "tok-for-tests-only";
pub const INDEX: &str = "00000000-0000-0000-0000-000000000001";
pub const SESSION: &str = "22222222-2222-2222-2222-222222222222";
pub const A1: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
pub const A2: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";
pub const AT: &str = "2026-01-02T03:04:05Z";

pub fn port(base: &str, ledger: Option<&str>) -> HttpPort {
    HttpPort::new(
        base,
        Secret::new(TOKEN.to_string()),
        ledger.map(String::from),
    )
}

pub fn record(id: &str, tool: &str, path: PathField) -> ActionRecord {
    let h = |c: &str| Hash64::parse(&c.repeat(64)).unwrap();
    ActionRecord {
        id: id.to_string(),
        line_id: "c".repeat(64),
        action: AgentAction {
            tool: tool.to_string(),
            path,
            args_hash: h("a"),
            result_hash: h("b"),
            status: Status::Recorded,
            at: UtcSeconds::parse(AT).unwrap(),
        },
    }
}

pub fn commit(index_version: Option<u64>) -> SessionCommit {
    SessionCommit {
        session_id: SESSION.to_string(),
        started_at: UtcSeconds::parse(AT).unwrap(),
        actions: vec![
            record(A1, "read", PathField::Repo("src/a.rs".into())),
            record(A2, "write", PathField::Redacted),
        ],
        index_version,
    }
}

pub fn session_data(state: &str, stopped: Value) -> Value {
    json!({"kind": "session", "state": state, "started_at": AT,
           "stopped_at": stopped, "actions": [A1, A2]})
}

pub fn index_path() -> String {
    format!("/ledgers/{LEDGER}/documents/sessions/{INDEX}")
}

pub fn blocks_path() -> String {
    format!("/ledgers/{LEDGER}/blocks")
}

pub fn digests_path() -> String {
    format!("/ledgers/{LEDGER}/digests")
}

pub fn block_ok() -> (&'static str, String, Reply) {
    ("POST", blocks_path(), Reply::new(201, json!({"height": 7})))
}

pub fn start(script: Vec<(&'static str, String, Reply)>) -> FakeServer {
    let script = script
        .iter()
        .map(|(m, p, r)| (*m, p.as_str(), r.clone()))
        .collect();
    FakeServer::start(script)
}

pub fn assert_common(w: &Value) {
    assert_eq!(w["actor"], "agent-witness");
    assert!(
        !w["reason"].as_str().unwrap_or("").is_empty(),
        "reason missing: {w}"
    );
    assert_eq!(w["op"], "put");
}
