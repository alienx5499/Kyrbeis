//! Replay use case: send a local journal to the ledger, once per Line (W5.1-W5.6, W2.3, W2.4).
//! Application layer: no IO, only the `Port` and `LineSource` traits.
mod report;

pub use report::{ReplayCause, ReplayFailure, ReplayReport, exit_code};

use std::collections::BTreeSet;

use crate::app::port::{
    ActionRecord, LineSource, PathCheck, Port, PortError, SessionCommit, SessionDoc, StopCommit,
};
use crate::domain::ids::{action_uuid, line_id, session_uuid};
use crate::domain::{AgentSession, DomainError, Line, PathField, SessionState, UtcSeconds};

/// Lines per session.
const CHUNK: usize = 1000;

/// Replay every valid Line of `source` the ledger does not have yet.
pub async fn replay(
    port: &impl Port,
    source: &impl LineSource,
    paths: &impl PathCheck,
    parse: &dyn Fn(&str) -> Result<Line, DomainError>,
    now: &dyn Fn() -> UtcSeconds,
) -> Result<ReplayReport, ReplayFailure> {
    let mut report = ReplayReport::default();
    let raw = source.lines().map_err(|e| ReplayFailure {
        cause: ReplayCause::Source(e),
        report,
    })?;
    report.read = raw.len();
    run(port, raw, paths, parse, now, &mut report)
        .await
        .map(|()| report)
        .map_err(|e| ReplayFailure {
            cause: ReplayCause::Port(e),
            report,
        })
}

async fn run(
    port: &impl Port,
    raw: Vec<crate::app::port::RawLine>,
    paths: &impl PathCheck,
    parse: &dyn Fn(&str) -> Result<Line, DomainError>,
    now: &dyn Fn() -> UtcSeconds,
    report: &mut ReplayReport,
) -> Result<(), PortError> {
    let mut pending: Vec<(ActionRecord, Line)> = Vec::new();
    let mut queued = BTreeSet::new();
    for l in &raw {
        let Ok(line) = parse(&l.0) else {
            report.invalid += 1;
            continue;
        };
        let line = recheck(line, paths);
        let id = action_uuid(l.0.as_bytes());
        if queued.contains(&id) || port.has_action(&id).await? {
            report.present += 1;
            continue;
        }
        queued.insert(id.clone());
        let record = ActionRecord {
            id,
            line_id: line_id(l.0.as_bytes()),
            action: line.clone().into_action(),
        };
        pending.push((record, line));
    }
    if pending.is_empty() {
        return Ok(());
    }
    close_open_session(port, now).await?;
    for chunk in pending.chunks(CHUNK) {
        send_chunk(port, chunk, now).await?;
        report.sent += chunk.len();
    }
    Ok(())
}

/// T2: a path read from the journal is checked again before it is published.
fn recheck(line: Line, paths: &impl PathCheck) -> Line {
    let checked = match line.path() {
        PathField::Repo(p) => paths.check(p),
        other => other.clone(),
    };
    line.with_path(checked)
}

/// W2.4: stop the last indexed session when it is started and all its actions exist.
async fn close_open_session(
    port: &impl Port,
    now: &dyn Fn() -> UtcSeconds,
) -> Result<(), PortError> {
    let Some(index) = port.read_index().await? else {
        return Ok(());
    };
    let Some(last) = index.sessions.last() else {
        return Ok(());
    };
    let Some(doc) = port.read_session(last).await? else {
        return Ok(());
    };
    if doc.state != SessionState::Started || !all_present(port, &doc).await? {
        return Ok(());
    }
    port.commit_stop(StopCommit {
        session_id: last.clone(),
        expected_version: doc.version,
        stopped_at: now(),
    })
    .await
}

async fn all_present(port: &impl Port, doc: &SessionDoc) -> Result<bool, PortError> {
    for id in &doc.actions {
        if !port.has_action(id).await? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// One session for one chunk: commit actions + session + index, then stop it.
/// The session spans its own actions (earliest to latest `at`), not the replay time.
/// A first Conflict re-reads the index and retries once; a second is an error.
async fn send_chunk(
    port: &impl Port,
    chunk: &[(ActionRecord, Line)],
    now: &dyn Fn() -> UtcSeconds,
) -> Result<(), PortError> {
    let actions: Vec<_> = chunk.iter().map(|(_, l)| l.clone().into_action()).collect();
    // The fixed `YYYY-MM-DDTHH:MM:SSZ` form sorts as text.
    let earliest = actions
        .iter()
        .map(|a| &a.at)
        .min_by(|a, b| a.as_str().cmp(b.as_str()));
    let latest = actions
        .iter()
        .map(|a| &a.at)
        .max_by(|a, b| a.as_str().cmp(b.as_str()));
    let started_at = earliest.cloned().unwrap_or_else(now);
    let mut session = AgentSession::start(started_at.clone());
    for action in actions.iter().cloned() {
        // A fresh session is started, so recording cannot fail.
        let _ = session.record(action);
    }
    let session_id = session_uuid(&chunk[0].0.line_id);
    let mut retried = false;
    loop {
        let index_version = port.read_index().await?.map(|i| i.version);
        let commit = SessionCommit {
            session_id: session_id.clone(),
            started_at: session.started_at().clone(),
            actions: chunk.iter().map(|(r, _)| r.clone()).collect(),
            index_version,
        };
        match port.commit_session(commit).await {
            Err(PortError::Conflict) if !retried => retried = true,
            other => {
                other?;
                break;
            }
        }
    }
    let mut stopped = session;
    let at = latest.cloned().unwrap_or_else(now);
    let _ = stopped.stop(at.clone());
    // Stop against the version the ledger actually stored, never an assumed one.
    let stored = port
        .read_session(&session_id)
        .await?
        .ok_or_else(|| PortError::Rejected("unknown_document".to_string()))?;
    port.commit_stop(StopCommit {
        session_id,
        expected_version: stored.version,
        stopped_at: at,
    })
    .await
}
