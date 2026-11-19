//! `Port` over the Kyrbeis HTTP API (W6.3 to W6.8, W7.4).
//! Five routes only; bearer token on writes only; no token in any error.
use std::time::Duration;

use reqwest::Client;
use serde_json::Value;

use crate::adapters::wire::{self, TABLE_ACTIONS, TABLE_SESSIONS};
use crate::app::config::Secret;
use crate::app::port::{
    DigestOutcome, IndexDoc, LedgerId, Port, PortError, SessionCommit, SessionDoc, StopCommit,
    Table,
};
use crate::domain::ids::INDEX_UUID;

const TIMEOUT: Duration = Duration::from_secs(30);

/// Ledger adapter. Holds the token privately; `Debug` never shows it.
pub struct HttpPort {
    base: String,
    token: Secret,
    client: Client,
    ledger: Option<String>,
}

impl std::fmt::Debug for HttpPort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpPort")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

/// Percent-encode one path segment (unreserved characters stay).
fn seg(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

impl HttpPort {
    pub fn new(base_url: &str, token: Secret, ledger_id: Option<String>) -> Self {
        let client = Client::builder()
            .timeout(TIMEOUT)
            .build()
            .unwrap_or_default();
        HttpPort {
            base: base_url.trim_end_matches('/').to_string(),
            token,
            client,
            ledger: ledger_id.filter(|l| !l.is_empty()),
        }
    }

    fn ledger_id(&self) -> Result<&str, PortError> {
        self.ledger
            .as_deref()
            .ok_or_else(|| PortError::Rejected("no_ledger".to_string()))
    }

    /// Send a write (bearer attached). Returns status and parsed body.
    async fn post(&self, path: &str, body: &Value) -> Result<(u16, Value), PortError> {
        let req = self
            .client
            .post(format!("{}{}", self.base, path))
            .bearer_auth(self.token.expose())
            .json(body);
        Self::finish(req).await
    }

    /// Send a read (no Authorization header).
    async fn get(&self, path: &str) -> Result<(u16, Value), PortError> {
        Self::finish(self.client.get(format!("{}{}", self.base, path))).await
    }

    async fn finish(req: reqwest::RequestBuilder) -> Result<(u16, Value), PortError> {
        let resp = req.send().await.map_err(|_| PortError::Unreachable)?;
        let status = resp.status().as_u16();
        let body = resp.json::<Value>().await.unwrap_or(Value::Null);
        Ok((status, body))
    }

    async fn write(&self, path: &str, body: &Value) -> Result<Value, PortError> {
        let (status, reply) = self.post(path, body).await?;
        if (200..300).contains(&status) {
            Ok(reply)
        } else {
            Err(wire::map_error(status, &reply))
        }
    }

    /// GET a document; `None` on 404 unknown_document.
    async fn document(&self, table: &str, id: &str) -> Result<Option<Value>, PortError> {
        let l = self.ledger_id()?;
        let path = format!("/ledgers/{}/documents/{}/{}", seg(l), seg(table), seg(id));
        let (status, body) = self.get(&path).await?;
        if wire::is_unknown_document(status, &body) {
            Ok(None)
        } else if (200..300).contains(&status) {
            Ok(Some(body))
        } else {
            Err(wire::map_error(status, &body))
        }
    }

    async fn commit_blocks(&self, writes: Vec<Value>) -> Result<(), PortError> {
        let l = self.ledger_id()?;
        let path = format!("/ledgers/{}/blocks", seg(l));
        self.write(&path, &wire::block_body(writes))
            .await
            .map(|_| ())
    }
}

impl Port for HttpPort {
    async fn create_ledger(&self) -> Result<LedgerId, PortError> {
        let reply = self.write("/ledgers", &wire::ledger_body()).await?;
        reply
            .get("id")
            .and_then(Value::as_str)
            .map(|id| LedgerId(id.to_string()))
            .ok_or_else(|| PortError::Rejected("malformed_response".to_string()))
    }

    async fn create_table(&self, ledger: &LedgerId, table: Table) -> Result<(), PortError> {
        let name = match table {
            Table::Sessions => TABLE_SESSIONS,
            Table::Actions => TABLE_ACTIONS,
        };
        let path = format!("/ledgers/{}/tables", seg(&ledger.0));
        let (status, body) = self.post(&path, &wire::table_body(name)).await?;
        if (200..300).contains(&status) || wire::is_table_exists(status, &body) {
            Ok(())
        } else {
            Err(wire::map_error(status, &body))
        }
    }

    async fn has_action(&self, id: &str) -> Result<bool, PortError> {
        Ok(self.document(TABLE_ACTIONS, id).await?.is_some())
    }

    async fn read_index(&self) -> Result<Option<IndexDoc>, PortError> {
        self.document(TABLE_SESSIONS, INDEX_UUID)
            .await?
            .as_ref()
            .map(wire::parse_index)
            .transpose()
    }

    async fn read_session(&self, id: &str) -> Result<Option<SessionDoc>, PortError> {
        self.document(TABLE_SESSIONS, id)
            .await?
            .as_ref()
            .map(wire::parse_session)
            .transpose()
    }

    async fn commit_session(&self, c: SessionCommit) -> Result<(), PortError> {
        let current = match c.index_version {
            // A missing index is written as a fresh list; the server's expected_version check decides.
            Some(_) => self.read_index().await?,
            None => None,
        };
        let ids: Vec<String> = c.actions.iter().map(|a| a.id.clone()).collect();
        let mut writes: Vec<Value> = c
            .actions
            .iter()
            .map(|a| {
                wire::write_item(
                    TABLE_ACTIONS,
                    &a.id,
                    wire::action_data(a),
                    "record action",
                    None,
                )
            })
            .collect();
        let session = wire::session_started_data(&c.started_at, &ids);
        writes.push(wire::write_item(
            TABLE_SESSIONS,
            &c.session_id,
            session,
            "start session",
            None,
        ));
        let index = wire::index_data(current.as_ref(), &c.session_id);
        writes.push(wire::write_item(
            TABLE_SESSIONS,
            INDEX_UUID,
            index,
            "index session",
            c.index_version,
        ));
        self.commit_blocks(writes).await
    }

    async fn commit_stop(&self, s: StopCommit) -> Result<(), PortError> {
        let current = self
            .read_session(&s.session_id)
            .await?
            .ok_or_else(|| PortError::Rejected("unknown_document".to_string()))?;
        let data = wire::session_stopped_data(&current, &s.stopped_at);
        let item = wire::write_item(
            TABLE_SESSIONS,
            &s.session_id,
            data,
            "stop session",
            Some(s.expected_version),
        );
        self.commit_blocks(vec![item]).await
    }

    async fn issue_digest(&self) -> Result<DigestOutcome, PortError> {
        let path = format!("/ledgers/{}/digests", seg(self.ledger_id()?));
        let (status, body) = self.post(&path, &serde_json::json!({})).await?;
        if (200..300).contains(&status) {
            Ok(DigestOutcome::Issued)
        } else if wire::is_digest_exists(status, &body) {
            Ok(DigestOutcome::AlreadyCovered)
        } else {
            Err(wire::map_error(status, &body))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_are_percent_encoded() {
        assert_eq!(seg("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(seg("a/b ?#"), "a%2Fb%20%3F%23");
    }

    #[test]
    fn debug_hides_token() {
        let p = HttpPort::new("http://x.example", Secret::new("tok-secret".into()), None);
        assert!(!format!("{p:?}").contains("tok-secret"));
    }
}
