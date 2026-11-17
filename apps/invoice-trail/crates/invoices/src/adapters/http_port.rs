//! HttpPort: the Port over the Kyrbeis HTTP API (I8.1-I8.4, I13.4, I15.2).
//! The bearer token goes on POST only. Errors never carry the token or a URL.
use super::wire;
use crate::app::port::{
    AnchorView, DigestView, InclusionView, Port, PortError, RevisionView, Stored, Write,
};
use crate::app::token::Token;
use reqwest::{Client, Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt;
use std::sync::Mutex;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(30);

pub struct HttpPort {
    client: Client,
    base: String,
    token: Option<Token>,
    /// The configured ledger id. When none is configured, `create_ledger` stores
    /// the id it just created, so the tables of a new business go into it.
    ledger: Mutex<Option<String>>,
}

impl fmt::Debug for HttpPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpPort")
            .field("has_token", &self.token.is_some())
            .field("ledger", &self.ledger())
            .finish_non_exhaustive()
    }
}

/// Percent-encode one path segment: only unreserved characters stay as they are.
fn seg(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A reply with a non-success status, reduced to its error code.
enum Failure {
    NotFound,
    Err(PortError),
}

impl HttpPort {
    pub fn new(base_url: &str, token: Option<Token>, ledger: Option<&str>) -> Self {
        let client = Client::builder()
            .timeout(TIMEOUT)
            .build()
            .expect("http client with default TLS settings builds");
        Self {
            client,
            base: base_url.trim_end_matches('/').to_string(),
            token,
            ledger: Mutex::new(ledger.map(str::to_string)),
        }
    }

    fn ledger(&self) -> Option<String> {
        self.ledger.lock().expect("ledger id lock").clone()
    }

    fn ledger_path(&self, rest: &str) -> Result<String, PortError> {
        let id = self
            .ledger()
            .ok_or_else(|| PortError::Rejected("no_ledger".into()))?;
        Ok(format!("/ledgers/{}{rest}", seg(&id)))
    }

    async fn send<B: Serialize>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&B>,
    ) -> Result<Result<reqwest::Response, Failure>, PortError> {
        let mut req = self
            .client
            .request(method.clone(), format!("{}{path}", self.base));
        if !query.is_empty() {
            req = req.query(query);
        }
        if method == Method::POST {
            if let Some(t) = &self.token {
                req = req.bearer_auth(t.expose());
            }
            req = req.json(&body);
        }
        let resp = req.send().await.map_err(|_| PortError::Unreachable)?;
        let status = resp.status();
        if status.is_success() {
            return Ok(Ok(resp));
        }
        if status == StatusCode::NOT_FOUND {
            return Ok(Err(Failure::NotFound));
        }
        let code = match resp.json::<wire::ErrorReply>().await {
            Ok(e) => e.error,
            Err(_) => format!("http_{}", status.as_u16()),
        };
        Ok(Err(Failure::Err(if code == "version_conflict" {
            PortError::Conflict
        } else {
            PortError::Rejected(code)
        })))
    }

    /// Send and decode; a 404 is an error here.
    async fn call<T: DeserializeOwned, B: Serialize>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&B>,
    ) -> Result<T, PortError> {
        match self.send(method, path, query, body).await? {
            Ok(r) => r.json().await.map_err(|_| bad_reply()),
            Err(Failure::NotFound) => Err(PortError::Rejected("not_found".into())),
            Err(Failure::Err(e)) => Err(e),
        }
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, PortError> {
        self.call(Method::GET, path, query, None::<&()>).await
    }

    /// Send and decode; a 404 is `None`.
    async fn get_opt<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, PortError> {
        match self.send(Method::GET, path, &[], None::<&()>).await? {
            Ok(r) => r.json().await.map(Some).map_err(|_| bad_reply()),
            Err(Failure::NotFound) => Ok(None),
            Err(Failure::Err(e)) => Err(e),
        }
    }

    async fn post_ignoring<B: Serialize>(&self, path: &str, body: &B) -> Result<(), PortError> {
        match self.send(Method::POST, path, &[], Some(body)).await? {
            Ok(_) => Ok(()),
            Err(Failure::NotFound) => Err(PortError::Rejected("not_found".into())),
            Err(Failure::Err(e)) => Err(e),
        }
    }
}

fn bad_reply() -> PortError {
    PortError::Rejected("bad_reply".into())
}

impl Port for HttpPort {
    async fn create_ledger(&self, name: &str) -> Result<String, PortError> {
        let body = wire::CreateLedgerBody { name };
        let r: wire::IdReply = self
            .call(Method::POST, "/ledgers", &[], Some(&body))
            .await?;
        let mut ledger = self.ledger.lock().expect("ledger id lock");
        if ledger.is_none() {
            *ledger = Some(r.id.clone());
        }
        Ok(r.id)
    }

    async fn create_table(&self, name: &str) -> Result<(), PortError> {
        let path = self.ledger_path("/tables")?;
        match self
            .post_ignoring(&path, &wire::CreateTableBody { name })
            .await
        {
            Err(PortError::Rejected(c)) if c == "table_exists" => Ok(()),
            other => other,
        }
    }

    async fn read(&self, table: &str, id: &str) -> Result<Option<Stored>, PortError> {
        let path = self.ledger_path(&format!("/documents/{}/{}", seg(table), seg(id)))?;
        Ok(self
            .get_opt::<wire::DocumentReply>(&path)
            .await?
            .map(Stored::from))
    }

    async fn commit(&self, writes: Vec<Write>) -> Result<(), PortError> {
        let path = self.ledger_path("/blocks")?;
        self.post_ignoring(&path, &wire::block_body(&writes)).await
    }

    async fn history(&self, table: &str, id: &str) -> Result<Vec<RevisionView>, PortError> {
        let path = self.ledger_path(&format!("/documents/{}/{}/history", seg(table), seg(id)))?;
        let revs: Vec<wire::RevisionReply> = self.get(&path, &[]).await?;
        Ok(revs.into_iter().map(Into::into).collect())
    }

    async fn digests(&self) -> Result<Vec<DigestView>, PortError> {
        let path = self.ledger_path("/digests")?;
        let ds: Vec<wire::DigestReply> = self.get(&path, &[]).await?;
        Ok(ds.into_iter().map(Into::into).collect())
    }

    async fn issue_digest(&self) -> Result<(), PortError> {
        let path = self.ledger_path("/digests")?;
        self.post_ignoring(&path, &serde_json::json!({})).await
    }

    async fn inclusion(&self, seq: u64, digest_id: &str) -> Result<InclusionView, PortError> {
        let path = self.ledger_path("/proofs/inclusion")?;
        let q = [("seq", seq.to_string()), ("digest", digest_id.to_string())];
        let r: wire::InclusionReply = self.get(&path, &q).await?;
        Ok(r.into_view(seq))
    }

    async fn anchor(&self, digest_id: &str) -> Result<Option<AnchorView>, PortError> {
        let path = self.ledger_path(&format!("/anchors/{}", seg(digest_id)))?;
        Ok(self
            .get_opt::<wire::AnchorReply>(&path)
            .await?
            .map(AnchorView::from))
    }
}
