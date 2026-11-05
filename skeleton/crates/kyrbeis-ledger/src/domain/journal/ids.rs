// Checked identifiers and counters. All derive Ord so they can key a BTreeMap.
use super::error::JournalError;
use kyrbeis_hash::{HashError, Meta, Op, PreimageInput, canonical_preimage};

const TABLE_NAME_MAX: usize = 63;

/// Name of one ledger.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LedgerId(String);

impl LedgerId {
    pub fn new(id: String) -> Self {
        LedgerId(id)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Identifier of one stored digest.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DigestId(String);

impl DigestId {
    pub fn new(id: String) -> Self {
        DigestId(id)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Position of a revision in the journal, from zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RevisionSeq(pub u64);

/// Position of a block, from zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BlockHeight(pub u64);

/// Version of one document, from zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64);

/// Table name: 1 to 63 characters in `a-z`, `0-9` or `_`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TableName(String);

impl TableName {
    pub fn new(name: &str) -> Result<Self, JournalError> {
        let valid = (1..=TABLE_NAME_MAX).contains(&name.len())
            && name
                .bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'));
        if valid {
            Ok(TableName(name.to_string()))
        } else {
            Err(JournalError::InvalidTableName)
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Document id: a lowercase hyphenated UUID, as `kyrbeis-hash` defines it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DocumentId(String);

impl DocumentId {
    pub fn new(id: &str) -> Result<Self, JournalError> {
        check_document_id(id).map_err(JournalError::Hash)?;
        Ok(DocumentId(id.to_string()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `kyrbeis-hash` keeps `validate_document_id` private, and it may not change.
/// `canonical_preimage` runs that check first, so a well-formed Delete preimage
/// fails only when the id is bad, with the same error.
fn check_document_id(id: &str) -> Result<(), HashError> {
    let probe = PreimageInput {
        v: 1,
        ledger: String::new(),
        seq: 0,
        block_height: 0,
        table: String::new(),
        document_id: id.to_string(),
        version: 0,
        op: Op::Delete,
        meta: Meta {
            actor: String::new(),
            reason: None,
            at: String::new(),
        },
        data: None,
    };
    canonical_preimage(&probe).map(|_| ())
}
