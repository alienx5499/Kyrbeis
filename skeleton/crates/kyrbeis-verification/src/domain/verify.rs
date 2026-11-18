//! The pipeline: revisions, digests, anchors, then one sorted report.
use std::collections::BTreeMap;
use std::fmt;

use kyrbeis_anchoring::domain::time::parse_utc;
use kyrbeis_ledger::domain::journal::DigestId;

use super::anchors::check_anchors;
use super::config::VerifyConfig;
use super::digests::check_digests;
use super::inputs::VerificationInputs;
use super::report::Report;
use super::revisions::check_revisions_with;

/// Why no report could be made from the inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyDomainError {
    /// `now` is not `YYYY-MM-DDTHH:MM:SSZ`, so no age can be judged.
    BadClock,
}

impl fmt::Display for VerifyDomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VerifyDomainError::BadClock => f.write_str("the clock time cannot be read"),
        }
    }
}

impl std::error::Error for VerifyDomainError {}

/// Runs every check and returns the report. The same inputs always give an
/// equal report. A missing check result is never turned into a finding.
pub fn verify(
    inputs: &VerificationInputs,
    cfg: &VerifyConfig,
) -> Result<Report, VerifyDomainError> {
    let now_secs = parse_utc(&inputs.now).map_err(|_| VerifyDomainError::BadClock)?;
    let revisions = check_revisions_with(&inputs.revisions, &inputs.undecodable);
    let mut findings = revisions.findings;
    findings.extend(check_digests(inputs, &findings));
    let (anchor_findings, incomplete) = check_anchors(inputs, cfg, now_secs);
    findings.extend(anchor_findings);
    let sizes: BTreeMap<DigestId, u64> = inputs
        .digests
        .iter()
        .map(|(id, d)| (id.clone(), d.tree_size))
        .collect();
    Ok(Report::new(
        findings,
        incomplete,
        revisions.truncated,
        &sizes,
    ))
}
