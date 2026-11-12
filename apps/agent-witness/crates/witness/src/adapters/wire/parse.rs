//! Parsing document replies (`version` and `canonical.data`).
use serde_json::Value;

use crate::app::port::{IndexDoc, PortError, SessionDoc};
use crate::domain::SessionState;

fn malformed() -> PortError {
    PortError::Rejected("malformed_document".to_string())
}

fn split(body: &Value) -> Result<(u64, &Value), PortError> {
    let version = body
        .get("version")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let data = body.pointer("/canonical/data").ok_or_else(malformed)?;
    Ok((version, data))
}

fn strings(v: &Value, key: &str) -> Result<Vec<String>, PortError> {
    v.get(key)
        .and_then(Value::as_array)
        .ok_or_else(malformed)?
        .iter()
        .map(|s| s.as_str().map(str::to_string).ok_or_else(malformed))
        .collect()
}

fn text(v: &Value, key: &str) -> Result<String, PortError> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(malformed)
}

/// Parse the index document reply.
pub fn parse_index(body: &Value) -> Result<IndexDoc, PortError> {
    let (version, data) = split(body)?;
    if data.get("kind").and_then(Value::as_str) != Some("index") {
        return Err(malformed());
    }
    Ok(IndexDoc {
        version,
        sessions: strings(data, "sessions")?,
    })
}

/// Parse a session document reply.
pub fn parse_session(body: &Value) -> Result<SessionDoc, PortError> {
    let (version, data) = split(body)?;
    if data.get("kind").and_then(Value::as_str) != Some("session") {
        return Err(malformed());
    }
    let state = match data.get("state").and_then(Value::as_str) {
        Some("started") => SessionState::Started,
        Some("stopped") => SessionState::Stopped,
        _ => return Err(malformed()),
    };
    let stopped_at = match data.get("stopped_at") {
        Some(Value::Null) | None => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err(malformed()),
    };
    Ok(SessionDoc {
        version,
        state,
        started_at: text(data, "started_at")?,
        stopped_at,
        actions: strings(data, "actions")?,
    })
}

#[cfg(test)]
mod tests {
    use super::super::data::{index_data, session_started_data, session_stopped_data};
    use super::*;
    use crate::domain::UtcSeconds;
    use serde_json::json;

    fn reply(version: u64, data: Value) -> Value {
        json!({"version": version, "canonical": {"data": data}})
    }

    #[test]
    fn session_round_trip() {
        let at = UtcSeconds::parse("2026-01-02T03:04:05Z").unwrap();
        let acts = vec!["a".to_string(), "b".to_string()];
        let s = parse_session(&reply(2, session_started_data(&at, &acts))).unwrap();
        assert_eq!(
            (s.version, s.state, s.stopped_at.clone()),
            (2, SessionState::Started, None)
        );
        assert_eq!(
            (s.started_at.as_str(), s.actions.clone()),
            (at.as_str(), acts)
        );
        let stop = UtcSeconds::parse("2026-01-02T04:00:00Z").unwrap();
        let t = parse_session(&reply(3, session_stopped_data(&s, &stop))).unwrap();
        assert_eq!(t.state, SessionState::Stopped);
        assert_eq!(t.stopped_at.as_deref(), Some(stop.as_str()));
        assert_eq!(t.actions, s.actions);
    }

    #[test]
    fn index_round_trip_appends() {
        let first = parse_index(&reply(1, index_data(None, "s1"))).unwrap();
        assert_eq!(first.sessions, vec!["s1"]);
        let next = parse_index(&reply(2, index_data(Some(&first), "s2"))).unwrap();
        assert_eq!(
            (next.version, next.sessions),
            (2, vec!["s1".to_string(), "s2".to_string()])
        );
    }

    #[test]
    fn wrong_kind_or_shape_is_rejected() {
        assert!(parse_index(&reply(1, json!({"kind": "session"}))).is_err());
        assert!(parse_session(&json!({"canonical": {"data": {}}})).is_err());
        assert!(parse_session(&reply(1, json!({"kind": "session", "state": "x"}))).is_err());
    }
}
