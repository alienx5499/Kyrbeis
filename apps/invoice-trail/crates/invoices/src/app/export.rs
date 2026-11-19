//! Export one invoice with its proofs (I10.1, I10.2, I15.6).
//! Requests: 3 + N. At most 8 proofs are in flight. `export_invoice` is a query and never
//! writes; `export_with_digest` is the command that may issue a covering digest first.
use std::future::Future;
use std::pin::Pin;
use std::task::Poll;

use super::bundle::{Bundle, build_bundle};
use super::business::INVOICES_TABLE;
use super::digest::{find_covering_digest, issue_covering_digest};
use super::error::AppError;
use super::issue::InvoiceId;
use super::port::{InclusionView, Port};

const IN_FLIGHT: usize = 8;

type Job<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// Poll all futures together and return their outputs in order.
async fn join_all<T>(mut jobs: Vec<Job<'_, T>>) -> Vec<T> {
    let mut out: Vec<Option<T>> = jobs.iter().map(|_| None).collect();
    std::future::poll_fn(|cx| {
        let mut pending = false;
        for (job, slot) in jobs.iter_mut().zip(out.iter_mut()) {
            if slot.is_none() {
                match job.as_mut().poll(cx) {
                    Poll::Ready(v) => *slot = Some(v),
                    Poll::Pending => pending = true,
                }
            }
        }
        if pending {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    })
    .await;
    out.into_iter().flatten().collect()
}

/// Query: the journal seq of the invoice's newest revision.
pub async fn newest_seq(port: &impl Port, id: &InvoiceId) -> Result<u64, AppError> {
    let history = port.history(INVOICES_TABLE, &id.0).await?;
    Ok(history.last().ok_or(AppError::NotFound)?.seq)
}

/// Export, first issuing a covering digest when `can_issue_digest` (the caller holds a token).
/// Without it, export only reads and needs a covering digest to exist.
pub async fn export_with_digest(
    port: &impl Port,
    id: &InvoiceId,
    can_issue_digest: bool,
) -> Result<Bundle, AppError> {
    if can_issue_digest {
        issue_covering_digest(port, newest_seq(port, id).await?).await?;
    }
    export_invoice(port, id).await
}

pub async fn export_invoice(port: &impl Port, id: &InvoiceId) -> Result<Bundle, AppError> {
    let history = port.history(INVOICES_TABLE, &id.0).await?;
    let newest = history.last().ok_or(AppError::NotFound)?.seq;
    let digest = find_covering_digest(port, newest).await?;

    let seqs: Vec<u64> = history.iter().map(|r| r.seq).collect();
    let mut inclusions: Vec<InclusionView> = Vec::with_capacity(seqs.len());
    for chunk in seqs.chunks(IN_FLIGHT) {
        let digest_id = digest.id.as_str();
        let jobs: Vec<Job<'_, _>> = chunk
            .iter()
            .map(|&seq| Box::pin(port.inclusion(seq, digest_id)) as Job<'_, _>)
            .collect();
        for r in join_all(jobs).await {
            inclusions.push(r?);
        }
    }
    let anchor = port.anchor(&digest.id).await?;
    build_bundle(&id.0, history, digest, inclusions, anchor)
}
