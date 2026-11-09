//! Request bodies (API-2.3). A write names a table, a document, an operation
//! and who wrote it. The time of the revision comes from the clock, never from
//! the request.
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, RevisionMeta, TableName, Version, WriteOp,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateLedgerRequest {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTableRequest {
    pub name: String,
}

/// `put` carries data; `delete` carries none.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum OpRequest {
    Put { data: Value },
    Delete,
}

/// Unknown fields are ignored: serde cannot combine `flatten` with
/// `deny_unknown_fields`.
#[derive(Debug, Clone, Deserialize)]
pub struct WriteRequest {
    pub table: String,
    pub document_id: String,
    #[serde(default)]
    pub expected_version: Option<u64>,
    #[serde(flatten)]
    pub op: OpRequest,
    pub actor: String,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockRequest {
    pub writes: Vec<WriteRequest>,
}

impl WriteRequest {
    /// Validates names and stamps the revision with `at`.
    pub fn into_write(self, at: &str) -> Result<DocumentWrite, AppError> {
        let op = match self.op {
            OpRequest::Put { data } => WriteOp::Put { data },
            OpRequest::Delete => WriteOp::Delete,
        };
        Ok(DocumentWrite {
            table: TableName::new(&self.table)?,
            document_id: DocumentId::new(&self.document_id)?,
            expected_version: self.expected_version.map(Version),
            op,
            meta: RevisionMeta {
                actor: self.actor,
                reason: self.reason,
                at: at.to_string(),
            },
        })
    }
}

impl BlockRequest {
    pub fn into_writes(self, at: &str) -> Result<Vec<DocumentWrite>, AppError> {
        self.writes.into_iter().map(|w| w.into_write(at)).collect()
    }
}
