//! Pure outbox event encoding (PGJ-14.1, PGJ-14.2). `kind` is the variant name;
//! the payload is a flat JSON object. Hashes are 64 lowercase hex characters.
use crate::hex::{decode_hash, encode_hash};
use kyrbeis_ledger::domain::journal::{
    BlockHeight, Digest, DocumentId, JournalEvent, RevisionSeq, TableName, Version,
};
use kyrbeis_ledger::{AppError, Hash};
use serde_json::{Map, Value, json};

fn bad() -> AppError {
    AppError::Store("bad outbox event".into())
}

pub fn encode_event(event: &JournalEvent) -> (&'static str, String) {
    let (kind, payload) = match event {
        JournalEvent::TableCreated { table } => {
            ("TableCreated", json!({ "table": table.as_str() }))
        }
        JournalEvent::BlockCommitted {
            height,
            first_seq,
            last_seq,
        } => (
            "BlockCommitted",
            json!({ "height": height.0, "first_seq": first_seq.0, "last_seq": last_seq.0 }),
        ),
        JournalEvent::RevisionAppended {
            seq,
            table,
            document_id,
            version,
            leaf_hash,
        } => (
            "RevisionAppended",
            json!({
                "seq": seq.0, "table": table.as_str(), "document_id": document_id.as_str(),
                "version": version.0, "leaf_hash": encode_hash(leaf_hash),
            }),
        ),
        JournalEvent::DigestCreated { digest } => (
            "DigestCreated",
            json!({
                "tip_seq": digest.tip_seq.0, "tree_size": digest.tree_size,
                "root": encode_hash(&digest.root), "issued_at": digest.issued_at,
            }),
        ),
    };
    (kind, payload.to_string())
}

pub fn decode_event(kind: &str, payload: &str) -> Result<JournalEvent, AppError> {
    let Value::Object(o) = serde_json::from_str(payload).map_err(|_| bad())? else {
        return Err(bad());
    };
    match kind {
        "TableCreated" => Ok(JournalEvent::TableCreated { table: table(&o)? }),
        "BlockCommitted" => Ok(JournalEvent::BlockCommitted {
            height: BlockHeight(num(&o, "height")?),
            first_seq: RevisionSeq(num(&o, "first_seq")?),
            last_seq: RevisionSeq(num(&o, "last_seq")?),
        }),
        "RevisionAppended" => Ok(JournalEvent::RevisionAppended {
            seq: RevisionSeq(num(&o, "seq")?),
            table: table(&o)?,
            document_id: DocumentId::new(text(&o, "document_id")?).map_err(|_| bad())?,
            version: Version(num(&o, "version")?),
            leaf_hash: hash(&o, "leaf_hash")?,
        }),
        "DigestCreated" => Ok(JournalEvent::DigestCreated {
            digest: Digest {
                tip_seq: RevisionSeq(num(&o, "tip_seq")?),
                tree_size: num(&o, "tree_size")?,
                root: hash(&o, "root")?,
                issued_at: text(&o, "issued_at")?.to_string(),
            },
        }),
        _ => Err(bad()),
    }
}

fn text<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a str, AppError> {
    o.get(key).and_then(Value::as_str).ok_or_else(bad)
}

fn num(o: &Map<String, Value>, key: &str) -> Result<u64, AppError> {
    o.get(key).and_then(Value::as_u64).ok_or_else(bad)
}

fn table(o: &Map<String, Value>) -> Result<TableName, AppError> {
    TableName::new(text(o, "table")?).map_err(|_| bad())
}

fn hash(o: &Map<String, Value>, key: &str) -> Result<Hash, AppError> {
    decode_hash(text(o, key)?).ok_or_else(bad)
}
