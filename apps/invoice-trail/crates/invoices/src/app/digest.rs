//! The digest that covers a revision: a query to find it and a command to issue one (I10.1).
use super::error::AppError;
use super::port::{DigestView, Port};

fn smallest_covering(digests: Vec<DigestView>, newest_seq: u64) -> Option<DigestView> {
    digests
        .into_iter()
        .filter(|d| d.tip_seq >= newest_seq)
        .min_by_key(|d| d.tip_seq)
}

/// Query: the digest with the smallest `tip_seq >= newest_seq`, or `NoCoveringDigest`.
pub async fn find_covering_digest(
    port: &impl Port,
    newest_seq: u64,
) -> Result<DigestView, AppError> {
    smallest_covering(port.digests().await?, newest_seq).ok_or(AppError::NoCoveringDigest)
}

/// Command: issue one digest unless one already covers `newest_seq`. Writes at most once.
pub async fn issue_covering_digest(port: &impl Port, newest_seq: u64) -> Result<(), AppError> {
    if smallest_covering(port.digests().await?, newest_seq).is_none() {
        port.issue_digest().await?;
    }
    Ok(())
}
