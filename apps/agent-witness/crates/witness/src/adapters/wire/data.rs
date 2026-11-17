//! Document `data` shapes (design.md "Document shapes").
use serde_json::{Value, json};

use crate::app::port::{ActionRecord, IndexDoc, SessionDoc};
use crate::domain::{PathField, UtcSeconds};

/// `actions/<uuid>` data. A path that is not in the repo is JSON null, with
/// `path_state` naming why; a repo path has no `path_state` key.
pub fn action_data(r: &ActionRecord) -> Value {
    let a = &r.action;
    let path = match &a.path {
        PathField::Repo(p) => json!(p),
        _ => Value::Null,
    };
    let mut data = json!({
        "kind": "action",
        "line_id": r.line_id,
        "tool": a.tool,
        "path": path,
        "args_hash": a.args_hash.as_str(),
        "result_hash": a.result_hash.as_str(),
        "status": a.status.as_str(),
        "at": a.at.as_str(),
    });
    if let Some(state) = a.path.state() {
        data["path_state"] = json!(state);
    }
    data
}

/// `sessions/<uuid>` data for a freshly started session.
pub fn session_started_data(started_at: &UtcSeconds, actions: &[String]) -> Value {
    json!({
        "kind": "session",
        "state": "started",
        "started_at": started_at.as_str(),
        "stopped_at": Value::Null,
        "actions": actions,
    })
}

/// `sessions/<uuid>` data for the stop revision, built from the session read.
pub fn session_stopped_data(current: &SessionDoc, stopped_at: &UtcSeconds) -> Value {
    json!({
        "kind": "session",
        "state": "stopped",
        "started_at": current.started_at,
        "stopped_at": stopped_at.as_str(),
        "actions": current.actions,
    })
}

/// Index data: the full ordered list, with `new_session` appended to `current`.
pub fn index_data(current: Option<&IndexDoc>, new_session: &str) -> Value {
    let mut sessions = current.map(|i| i.sessions.clone()).unwrap_or_default();
    sessions.push(new_session.to_string());
    json!({ "kind": "index", "sessions": sessions })
}
