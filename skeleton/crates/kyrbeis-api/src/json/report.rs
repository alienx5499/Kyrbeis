//! Verification reports: each tamper finding names exactly where history no
//! longer matches.
use super::hex;
use kyrbeis_verification::domain::{IncompleteCheck, IncompleteReason, Report, TamperFinding};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FindingJson {
    RevisionAltered {
        seq: u64,
        table: String,
        document_id: String,
        version: u64,
        expected_leaf: String,
        actual_leaf: String,
    },
    RevisionMissing {
        seq: u64,
    },
    RevisionInjected {
        seq: u64,
    },
    DigestMismatch {
        digest_id: String,
        expected_root: String,
        actual_root: String,
    },
    DigestMissing {
        tree_size: u64,
    },
    TipRegressed {
        mirrored_size: u64,
        stored_size: u64,
    },
    AnchorMismatch {
        digest_id: String,
        bitcoin_height: u64,
    },
    AnchorMissing {
        digest_id: String,
    },
    RevisionUndecodable {
        seq: u64,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct IncompleteJson {
    pub digest_id: String,
    pub bitcoin_height: u64,
    pub reason: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReportJson {
    pub findings: Vec<FindingJson>,
    pub incomplete: Vec<IncompleteJson>,
    pub truncated: bool,
    pub clean: bool,
    pub complete: bool,
}

fn finding(f: &TamperFinding) -> FindingJson {
    match f {
        TamperFinding::RevisionAltered {
            seq,
            table,
            document_id,
            version,
            expected_leaf,
            actual_leaf,
        } => FindingJson::RevisionAltered {
            seq: seq.0,
            table: table.as_str().to_string(),
            document_id: document_id.as_str().to_string(),
            version: version.0,
            expected_leaf: hex(expected_leaf),
            actual_leaf: hex(actual_leaf),
        },
        TamperFinding::RevisionMissing { seq } => FindingJson::RevisionMissing { seq: seq.0 },
        TamperFinding::RevisionInjected { seq } => FindingJson::RevisionInjected { seq: seq.0 },
        TamperFinding::DigestMismatch {
            digest_id,
            expected_root,
            actual_root,
        } => FindingJson::DigestMismatch {
            digest_id: digest_id.as_str().to_string(),
            expected_root: hex(expected_root),
            actual_root: hex(actual_root),
        },
        TamperFinding::DigestMissing { tree_size } => FindingJson::DigestMissing {
            tree_size: *tree_size,
        },
        TamperFinding::TipRegressed {
            mirrored_size,
            stored_size,
        } => FindingJson::TipRegressed {
            mirrored_size: *mirrored_size,
            stored_size: *stored_size,
        },
        TamperFinding::AnchorMismatch {
            digest_id,
            bitcoin_height,
        } => FindingJson::AnchorMismatch {
            digest_id: digest_id.as_str().to_string(),
            bitcoin_height: *bitcoin_height,
        },
        TamperFinding::AnchorMissing { digest_id } => FindingJson::AnchorMissing {
            digest_id: digest_id.as_str().to_string(),
        },
        TamperFinding::RevisionUndecodable { seq } => {
            FindingJson::RevisionUndecodable { seq: seq.0 }
        }
    }
}

fn incomplete(c: &IncompleteCheck) -> IncompleteJson {
    let reason = match c.reason {
        IncompleteReason::HeadersDisagree => "headers_disagree",
        IncompleteReason::HeadersUnavailable => "headers_unavailable",
        IncompleteReason::HeaderNotFound => "header_not_found",
    };
    IncompleteJson {
        digest_id: c.digest_id.as_str().to_string(),
        bitcoin_height: c.bitcoin_height,
        reason,
    }
}

pub fn report_json(r: &Report) -> ReportJson {
    ReportJson {
        findings: r.findings.iter().map(finding).collect(),
        incomplete: r.incomplete.iter().map(incomplete).collect(),
        truncated: r.truncated,
        clean: r.clean(),
        complete: r.complete(),
    }
}
