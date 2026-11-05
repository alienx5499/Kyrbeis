// What a caller asks the journal to record.
use super::ids::{DocumentId, TableName, Version};
use serde_json::Value;

/// Who changed a document, why, and when. `at` is an RFC 3339 string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionMeta {
    pub actor: String,
    pub reason: Option<String>,
    pub at: String,
}

/// Put carries the new document data; Delete adds a delete revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteOp {
    Put { data: Value },
    Delete,
}

/// One write of a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentWrite {
    pub table: TableName,
    pub document_id: DocumentId,
    pub expected_version: Option<Version>,
    pub op: WriteOp,
    pub meta: RevisionMeta,
}
