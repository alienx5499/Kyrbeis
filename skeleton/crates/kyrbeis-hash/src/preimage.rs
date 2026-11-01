use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A revision's preimage before hashing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreimageInput {
    pub v: u32,
    pub ledger: String,
    pub seq: u64,
    pub block_height: u64,
    pub table: String,
    pub document_id: String,
    pub version: u64,
    pub op: Op,
    pub meta: Meta,
    pub data: Option<Value>,
}

/// Operation type: put or delete.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Put,
    Delete,
}

/// Metadata about who performed the operation and when.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub actor: String,
    pub reason: Option<String>,
    pub at: String,
}

use crate::error::HashError;

/// Validate document_id is a lowercase UUID in hyphenated format.
pub fn validate_document_id(document_id: &str) -> Result<(), HashError> {
    // Parse as UUID and check format
    match uuid::Uuid::parse_str(document_id) {
        Ok(parsed) => {
            // Check it's lowercase hyphenated format by comparing to the hyphenated() output
            if parsed.hyphenated().to_string() == document_id {
                Ok(())
            } else {
                Err(HashError::InvalidDocumentId)
            }
        }
        Err(_) => Err(HashError::InvalidDocumentId),
    }
}

/// Validate operation/data consistency.
pub fn validate_op_data(op: &Op, data: &Option<Value>) -> Result<(), HashError> {
    match (op, data) {
        (Op::Delete, Some(_)) => Err(HashError::DataOnDelete),
        (Op::Put, None) => Err(HashError::MissingDataOnPut),
        _ => Ok(()),
    }
}
