//! The MCP tools (MCP-1.1). Each is one call to the matching API route through
//! the Api_Client. Failures return a tool error holding the API's error code and
//! message only (MCP-1.3).
use crate::client::{ApiClient, ToolError};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RecordFactParams {
    /// Ledger id.
    pub ledger: String,
    /// Table name inside the ledger.
    pub table: String,
    /// Document id; a new id creates the document, an existing id adds a revision.
    pub document_id: String,
    /// The document data as JSON. Numbers must be integers below 2^53.
    pub data: Value,
    /// Who or what makes the change.
    pub actor: String,
    /// Why the change is made.
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct HistoryParams {
    /// Ledger id.
    pub ledger: String,
    /// Table name.
    pub table: String,
    /// Document id.
    pub document_id: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct HeadParams {
    /// Ledger id.
    pub ledger: String,
    /// Table name.
    pub table: String,
    /// Document id.
    pub document_id: String,
    /// Digest id; the newest revision at or below its tip is returned.
    pub digest_id: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct VerifyParams {
    /// Ledger id.
    pub ledger: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct DigestParams {
    /// Ledger id.
    pub ledger: String,
    /// Digest id; the newest digest when omitted.
    pub digest_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ProveParams {
    /// Ledger id.
    pub ledger: String,
    /// Journal sequence number of the revision to prove.
    pub seq: u64,
    /// Digest id the proof is built against.
    pub digest_id: String,
}

#[derive(Debug, Clone)]
pub struct KyrbeisTools {
    client: ApiClient,
    tool_router: ToolRouter<Self>,
}

fn text(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

fn fail(e: ToolError) -> String {
    e.to_string()
}

#[tool_router]
impl KyrbeisTools {
    pub fn new(client: ApiClient) -> Self {
        Self {
            client,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Record a fact: write one revision of a document. Needs KYRBEIS_API_TOKEN."
    )]
    pub async fn record_fact(
        &self,
        Parameters(p): Parameters<RecordFactParams>,
    ) -> Result<String, String> {
        if !self.client.has_token() {
            return Err(fail(ToolError::new(
                "token_missing",
                "KYRBEIS_API_TOKEN is not set; record_fact needs it",
            )));
        }
        let body = json!({"writes": [{
            "table": p.table, "document_id": p.document_id, "op": "put",
            "data": p.data, "actor": p.actor, "reason": p.reason,
        }]});
        let v = self
            .client
            .post(&["ledgers", &p.ledger, "blocks"], &body)
            .await
            .map_err(fail)?;
        let height = v["height"]
            .as_u64()
            .map_or_else(|| "unknown".to_string(), |h| h.to_string());
        Ok(format!(
            "recorded {} in {} at height {height}",
            p.document_id, p.table
        ))
    }

    #[tool(
        description = "Get every revision of a document, oldest first, superseded ones included."
    )]
    pub async fn history(
        &self,
        Parameters(p): Parameters<HistoryParams>,
    ) -> Result<String, String> {
        let segs = [
            "ledgers",
            &p.ledger,
            "documents",
            &p.table,
            &p.document_id,
            "history",
        ];
        self.client
            .get(&segs, &[])
            .await
            .map(|v| text(&v))
            .map_err(fail)
    }

    #[tool(
        description = "Get the newest revision of a document at a digest, with its inclusion proof."
    )]
    pub async fn head(&self, Parameters(p): Parameters<HeadParams>) -> Result<String, String> {
        let segs = [
            "ledgers",
            &p.ledger,
            "documents",
            &p.table,
            &p.document_id,
            "head",
        ];
        self.client
            .get(&segs, &[("digest", p.digest_id)])
            .await
            .map(|v| text(&v))
            .map_err(fail)
    }

    #[tool(
        description = "Verify a ledger: recompute digests and compare with stored digests, anchors and the mirror."
    )]
    pub async fn verify(&self, Parameters(p): Parameters<VerifyParams>) -> Result<String, String> {
        let v = self
            .client
            .get(&["ledgers", &p.ledger, "verify"], &[])
            .await
            .map_err(fail)?;
        Ok(verify_text(&v))
    }

    #[tool(description = "Get a digest of a ledger: the newest, or the one with the given id.")]
    pub async fn get_digest(
        &self,
        Parameters(p): Parameters<DigestParams>,
    ) -> Result<String, String> {
        let v = self
            .client
            .get(&["ledgers", &p.ledger, "digests"], &[])
            .await
            .map_err(fail)?;
        let rows = v.as_array().cloned().unwrap_or_default();
        let found = match &p.digest_id {
            Some(id) => rows.iter().find(|d| d["id"] == id.as_str()),
            None => rows
                .iter()
                .max_by_key(|d| (d["tip_seq"].as_u64(), d["tree_size"].as_u64())),
        };
        found.map(text).ok_or_else(|| {
            fail(ToolError::new(
                "unknown_digest",
                "no matching digest exists",
            ))
        })
    }

    #[tool(
        description = "Get an inclusion proof that a revision is in the journal, against a digest."
    )]
    pub async fn prove(&self, Parameters(p): Parameters<ProveParams>) -> Result<String, String> {
        let query = [("seq", p.seq.to_string()), ("digest", p.digest_id)];
        let segs = ["ledgers", &p.ledger, "proofs", "inclusion"];
        self.client
            .get(&segs, &query)
            .await
            .map(|v| text(&v))
            .map_err(fail)
    }
}

/// Says "clean" only when the report's `clean` is true (MCP-1.5).
fn verify_text(report: &Value) -> String {
    let incomplete = report["incomplete"].as_array().map_or(0, Vec::len);
    if report["clean"] == true {
        return match incomplete {
            0 => "clean: no tamper findings".to_string(),
            n => format!("clean: no tamper findings, but {n} checks were incomplete"),
        };
    }
    let findings = report["findings"].as_array().cloned().unwrap_or_default();
    format!(
        "{} tamper findings:\n{}",
        findings.len(),
        text(&Value::Array(findings))
    )
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for KyrbeisTools {}
