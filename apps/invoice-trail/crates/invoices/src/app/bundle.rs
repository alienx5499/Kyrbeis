//! The proof bundle of one invoice: a pure query over views (I10.1, I10.2).
use serde::Serialize;
use serde_json::Value;

use super::error::AppError;
use super::port::{AnchorView, DigestView, InclusionView, RevisionView};

/// Shown when the digest has no anchor row yet.
pub const NOT_YET_ANCHORED: &str = "not yet anchored";

#[derive(Debug, Clone, Serialize)]
pub struct BundleInclusion {
    pub leaf_index: u64,
    pub tree_size: u64,
    pub path: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BundleRevision {
    pub seq: u64,
    pub version: u64,
    pub leaf_hash: String,
    pub canonical: Value,
    pub inclusion: Option<BundleInclusion>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BundleDigest {
    pub id: String,
    pub tip_seq: u64,
    pub tree_size: u64,
    pub root: String,
}

/// An anchor as reported, or the text "not yet anchored".
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum AnchorJson {
    Text(String),
    Reported(Reported),
}

#[derive(Debug, Clone, Serialize)]
pub struct Reported {
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitcoin_height: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitcoin_block_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_hex: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Bundle {
    pub format: &'static str,
    pub version: u32,
    pub document_id: String,
    /// Claim: version and seq of the newest revision of this invoice (H2.1).
    pub newest_version: u64,
    pub newest_seq: u64,
    pub number: Value,
    pub current: Value,
    pub revisions: Vec<BundleRevision>,
    pub digest: Option<BundleDigest>,
    pub anchor: AnchorJson,
}

/// Build the bundle. `inclusions` holds one proof per revision, in the same order.
pub fn build_bundle(
    document_id: &str,
    history: Vec<RevisionView>,
    digest: DigestView,
    inclusions: Vec<InclusionView>,
    anchor: Option<AnchorView>,
) -> Result<Bundle, AppError> {
    let newest = history.last().ok_or(AppError::NotFound)?;
    let (newest_version, newest_seq) = (newest.version, newest.seq);
    let current = newest.canonical["data"].clone();
    let number = current["number"].clone();
    let revisions = history
        .into_iter()
        .zip(inclusions)
        .map(|(r, i)| BundleRevision {
            seq: r.seq,
            version: r.version,
            leaf_hash: r.leaf_hash,
            canonical: r.canonical,
            inclusion: Some(BundleInclusion {
                leaf_index: i.seq,
                tree_size: i.tree_size,
                path: i.path,
            }),
        })
        .collect();
    Ok(Bundle {
        format: "invoice-trail-bundle",
        version: 1,
        document_id: document_id.to_owned(),
        newest_version,
        newest_seq,
        number,
        current,
        revisions,
        digest: Some(BundleDigest {
            id: digest.id,
            tip_seq: digest.tip_seq,
            tree_size: digest.tree_size,
            root: digest.root,
        }),
        anchor: match anchor {
            None => AnchorJson::Text(NOT_YET_ANCHORED.to_owned()),
            Some(a) => AnchorJson::Reported(Reported {
                state: a.state,
                bitcoin_height: a.bitcoin_height,
                bitcoin_block_hash: a.bitcoin_block_hash,
                proof_hex: a.proof_hex,
            }),
        },
    })
}
