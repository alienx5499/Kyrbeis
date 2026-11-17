//! One validated line of the local hook journal. No IO; parses a string only.
use super::{AgentAction, DomainError, Hash64, PathField, Status, UtcSeconds};
use serde_json::Value;

/// A hook journal line whose fields have all been validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    tool: String,
    path: PathField,
    args_hash: Hash64,
    result_hash: Hash64,
    at: UtcSeconds,
}

fn text<'a>(v: &'a Value, key: &str, field: &'static str) -> Result<&'a str, DomainError> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or(DomainError::new(field))
}

fn path_of(v: &Value) -> Result<PathField, DomainError> {
    match v.get("path") {
        None | Some(Value::Null) => Ok(v
            .get("path_state")
            .and_then(Value::as_str)
            .and_then(PathField::from_state)
            .unwrap_or(PathField::NoFile)),
        Some(Value::String(s)) if s == "[redacted]" => Ok(PathField::Redacted),
        Some(Value::String(s)) => Ok(PathField::Repo(s.clone())),
        Some(_) => Err(DomainError::new("path")),
    }
}

impl Line {
    /// Parse one JSON line. Unknown fields are ignored; errors name the field only.
    pub fn parse(s: &str) -> Result<Line, DomainError> {
        let v: Value = serde_json::from_str(s).map_err(|_| DomainError::new("line"))?;
        if !v.is_object() {
            return Err(DomainError::new("line"));
        }
        let tool = text(&v, "tool", "tool")?.to_string();
        let path = path_of(&v)?;
        let args_hash = Hash64::parse(text(&v, "input_sha256", "args_hash")?)
            .map_err(|e| e.with_field("args_hash"))?;
        let result_hash = Hash64::parse(text(&v, "output_sha256", "result_hash")?)
            .map_err(|e| e.with_field("result_hash"))?;
        let at = UtcSeconds::parse(text(&v, "at", "at")?).map_err(|e| e.with_field("at"))?;
        Ok(Line {
            tool,
            path,
            args_hash,
            result_hash,
            at,
        })
    }

    /// The path as the journal line wrote it.
    pub fn path(&self) -> &PathField {
        &self.path
    }

    /// The same line with its path replaced (used after the path is re-checked).
    pub fn with_path(mut self, path: PathField) -> Line {
        self.path = path;
        self
    }

    /// The action this line records; status is always `recorded`.
    pub fn into_action(self) -> AgentAction {
        AgentAction {
            tool: self.tool,
            path: self.path,
            args_hash: self.args_hash,
            result_hash: self.result_hash,
            status: Status::Recorded,
            at: self.at,
        }
    }
}
