//! The newest revision of a document at a digest, with its inclusion proof.
use super::proof::InclusionJson;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct HeadJson {
    pub version: u64,
    pub seq: u64,
    pub leaf_hash: String,
    pub inclusion: InclusionJson,
}
