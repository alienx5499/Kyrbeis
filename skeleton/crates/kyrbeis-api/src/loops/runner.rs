//! Runs the loops (LOOP-1.1, LOOP-2.1, LOOP-3). Each pass runs in its own
//! spawned task, so an error or a panic never reaches the caller or the HTTP
//! server, and the schedule advances either way.
use super::due::due;
use super::{anchor, digest, purge};
use crate::backend::Backend;
use crate::clock::LoopClock;
use crate::http::error::ApiError;
use kyrbeis_ledger::AppError;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinHandle;

pub const DIGEST_INTERVAL_SECS: u64 = 3600;
// Neon suspends an idle compute after 5 minutes; these stay above that so the
// database can sleep between passes. A Bitcoin confirmation takes about an hour.
pub const ANCHOR_INTERVAL_SECS: u64 = 900;
pub use kyrbeis_sandbox::domain::notice::PURGE_INTERVAL_SECS;
const _: () = assert!(ANCHOR_INTERVAL_SECS > 300 && PURGE_INTERVAL_SECS > 300);
const POLL: Duration = Duration::from_secs(1);

/// A boxed pass, ready to spawn.
pub type JobFut = Pin<Box<dyn Future<Output = Result<(), AppError>> + Send>>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoopState {
    pub last: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    NotDue,
    Done,
    Failed,
    Panicked,
}

pub fn digest_job(backend: &Arc<dyn Backend>) -> JobFut {
    let b = Arc::clone(backend);
    Box::pin(async move { digest::pass(&*b).await.map(|_| ()) })
}

pub fn anchor_job(backend: &Arc<dyn Backend>) -> JobFut {
    let b = Arc::clone(backend);
    Box::pin(async move { anchor::pass(&*b).await.map(|_| ()) })
}

pub fn purge_job(backend: &Arc<dyn Backend>) -> JobFut {
    let b = Arc::clone(backend);
    Box::pin(async move { purge::pass(&*b).await })
}

/// Runs `job` when due. `last` advances before the pass runs. An `Err` logs the
/// job name and its code only; a panic logs the job name. `name` is one of
/// "digest", "anchor", "purge" (the mirror sync runs inside the anchor tick).
pub async fn step<F>(
    name: &'static str,
    state: &mut LoopState,
    now: u64,
    interval: u64,
    job: F,
) -> StepOutcome
where
    F: FnOnce() -> JobFut,
{
    if !due(state.last, now, interval) {
        return StepOutcome::NotDue;
    }
    state.last = Some(now);
    match tokio::spawn(job()).await {
        Ok(Ok(())) => StepOutcome::Done,
        Ok(Err(e)) => {
            eprintln!(
                "kyrbeis-api: loop {name} failed: {}",
                ApiError::from(e).code
            );
            StepOutcome::Failed
        }
        Err(_) => {
            eprintln!("kyrbeis-api: loop {name} panicked");
            StepOutcome::Panicked
        }
    }
}

/// Polls the clock once a second and runs `make()` whenever due. Never returns.
pub async fn run<M>(name: &'static str, clock: Arc<dyn LoopClock>, interval: u64, make: M)
where
    M: Fn() -> JobFut,
{
    let mut state = LoopState::default();
    loop {
        step(name, &mut state, clock.now_secs(), interval, &make).await;
        tokio::time::sleep(POLL).await;
    }
}

/// Starts the digest, anchor and purge loops as separate tasks.
pub fn spawn_loops(backend: Arc<dyn Backend>, clock: Arc<dyn LoopClock>) -> Vec<JoinHandle<()>> {
    let (b1, c1) = (Arc::clone(&backend), Arc::clone(&clock));
    let digest = tokio::spawn(async move {
        run("digest", c1, DIGEST_INTERVAL_SECS, move || digest_job(&b1)).await
    });
    let (b2, c2) = (Arc::clone(&backend), Arc::clone(&clock));
    let anchor = tokio::spawn(async move {
        run("anchor", c2, ANCHOR_INTERVAL_SECS, move || anchor_job(&b2)).await
    });
    let purge = tokio::spawn(async move {
        run("purge", clock, PURGE_INTERVAL_SECS, move || {
            purge_job(&backend)
        })
        .await
    });
    vec![digest, anchor, purge]
}
