//! Wire format of the Kyrbeis HTTP API. Pure: no network, no clock.
//! The only module that knows API terms (W6.7, W10.1).
mod data;
mod parse;

use serde_json::{Value, json};

use crate::app::port::PortError;

pub use data::{action_data, index_data, session_started_data, session_stopped_data};
pub use parse::{parse_index, parse_session};

/// Actor recorded on every write.
pub const ACTOR: &str = "agent-witness";
/// Tables the Witness uses.
pub const TABLE_SESSIONS: &str = "sessions";
pub const TABLE_ACTIONS: &str = "actions";
/// Ledger name sent on creation.
pub const LEDGER_NAME: &str = "agent-witness";

/// The only write operation this adapter can express. There is no delete (W6.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Put,
}

impl Op {
    fn as_str(self) -> &'static str {
        match self {
            Op::Put => "put",
        }
    }
}

/// One write item for a block. `expected_version` is set only when updating.
pub fn write_item(
    table: &str,
    document_id: &str,
    data: Value,
    reason: &str,
    expected_version: Option<u64>,
) -> Value {
    let mut w = json!({
        "table": table,
        "document_id": document_id,
        "op": Op::Put.as_str(),
        "data": data,
        "actor": ACTOR,
        "reason": reason,
    });
    if let Some(v) = expected_version {
        w["expected_version"] = json!(v);
    }
    w
}

/// Body of `POST /ledgers/{l}/blocks`.
pub fn block_body(writes: Vec<Value>) -> Value {
    json!({ "writes": writes })
}

/// Body of `POST /ledgers`.
pub fn ledger_body() -> Value {
    json!({ "name": LEDGER_NAME })
}

/// Body of `POST /ledgers/{l}/tables`.
pub fn table_body(name: &str) -> Value {
    json!({ "name": name })
}

/// The `error` code of an `{error, message}` body, if present. The message is dropped.
pub fn error_code(body: &Value) -> Option<String> {
    body.get("error")
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Map a non-success reply to a `PortError`. Message text is never carried over (W7.4).
pub fn map_error(status: u16, body: &Value) -> PortError {
    match error_code(body).as_deref() {
        Some("version_conflict") => PortError::Conflict,
        Some(code) => PortError::Rejected(code.to_string()),
        None => PortError::Rejected(format!("http_{status}")),
    }
}

/// True when a reply body means "no such document".
pub fn is_unknown_document(status: u16, body: &Value) -> bool {
    status == 404 && error_code(body).as_deref() == Some("unknown_document")
}

/// True when a reply body means the table already exists (success for `init`, W6.2).
pub fn is_table_exists(status: u16, body: &Value) -> bool {
    status == 409 && error_code(body).as_deref() == Some("table_exists")
}

/// True when a digest already covers the ledger's current size (success for a digest request).
pub fn is_digest_exists(status: u16, body: &Value) -> bool {
    status == 409 && error_code(body).as_deref() == Some("digest_exists")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_item_has_put_actor_reason_and_optional_version() {
        let w = write_item(
            "actions",
            "id",
            json!({"kind": "action"}),
            "record action",
            None,
        );
        assert_eq!(w["op"], "put");
        assert_eq!(w["actor"], "agent-witness");
        assert!(w.get("expected_version").is_none());
        let w = write_item("sessions", "id", json!({}), "stop session", Some(4));
        assert_eq!(w["expected_version"], 4);
        assert_eq!(block_body(vec![w.clone()]), json!({"writes": [w]}));
    }

    #[test]
    fn error_mapping_never_carries_message() {
        let b = json!({"error": "version_conflict", "message": "secret-text"});
        assert_eq!(map_error(409, &b), PortError::Conflict);
        let b = json!({"error": "invalid_write", "message": "secret-text"});
        let e = map_error(400, &b);
        assert_eq!(e, PortError::Rejected("invalid_write".into()));
        assert!(!format!("{e} {e:?}").contains("secret-text"));
        assert_eq!(
            map_error(502, &json!("<html>")),
            PortError::Rejected("http_502".into())
        );
    }

    #[test]
    fn classifiers() {
        let nf = json!({"error": "unknown_document", "message": "x"});
        assert!(is_unknown_document(404, &nf));
        assert!(!is_unknown_document(500, &nf));
        let te = json!({"error": "table_exists", "message": "x"});
        assert!(is_table_exists(409, &te));
        assert!(!is_table_exists(409, &nf));
    }
}
