//! Replay use case: send a local journal to the ledger, once per Line (W5.1-W5.6, W2.3, W2.4).
//! Application layer: no IO, only the `Port` and `LineSource` traits.
mod report;

pub use report::{ReplayCause, ReplayFailure, ReplayReport, exit_code};

use std::collections::HashSet;

use crate::app::port::{
    ActionRecord, LineSource, PathCheck, Port, PortError, RawLine, SessionCommit, SessionDoc,
    StopCommit,
};
use crate::domain::ids::{action_uuid, line_id, session_uuid};
use crate::domain::{DomainError, Line, PathField, SessionState, UtcSeconds};

/// Lines per session.
const CHUNK: usize = 1000;
/// Sessions per digest: a 15k-line replay leaves 8 digests at different points in its history.
const SESSIONS_PER_DIGEST: usize = 2;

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
        .map_err(|cause| ReplayFailure { cause, report })
}

async fn run(
    port: &impl Port,
    raw: Vec<RawLine>,
    paths: &impl PathCheck,
    parse: &dyn Fn(&str) -> Result<Line, DomainError>,
    now: &dyn Fn() -> UtcSeconds,
    report: &mut ReplayReport,
) -> Result<(), ReplayCause> {
    let mut pending: Vec<ActionRecord> = Vec::new();
    // Ids stored on the ledger or already queued in this run.
    let mut seen = stored_actions(port).await?;
    for l in &raw {
        let Ok(line) = parse(&l.0) else {
            report.invalid += 1;
            continue;
        };
        let line = recheck(line, paths);
        let id = action_uuid(l.0.as_bytes());
        if !seen.insert(id.clone()) {
            report.present += 1;
            continue;
        }
        pending.push(ActionRecord {
            id,
            line_id: line_id(l.0.as_bytes()),
            action: line.into_action(),
        });
    }
    if pending.is_empty() {
        return Ok(());
    }
    close_open_session(port, now).await?;
    let sessions = pending.len().div_ceil(CHUNK);
    for (i, chunk) in pending.chunks(CHUNK).enumerate() {
        send_chunk(port, chunk, now).await?;
        report.sent += chunk.len();
        if (i + 1) % SESSIONS_PER_DIGEST == 0 || i + 1 == sessions {
            port.issue_digest().await?;
        }
    }
    Ok(())
}

/// Every action id the ledger holds: one index read plus one read per indexed session.
/// Complete because a block writes actions, their session and the index entry together (W6.4).
async fn stored_actions(port: &impl Port) -> Result<HashSet<String>, PortError> {
    let mut ids = HashSet::new();
    let Some(index) = port.read_index().await? else {
        return Ok(ids);
    };
    for session in &index.sessions {
        if let Some(doc) = port.read_session(session).await? {
            ids.extend(doc.actions);
        }
    }
    Ok(ids)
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
/// A first Conflict re-reads the index and retries once; a second is an error.
async fn send_chunk(
    port: &impl Port,
    chunk: &[ActionRecord],
    now: &dyn Fn() -> UtcSeconds,
) -> Result<(), ReplayCause> {
    let (started_at, stopped_at) = session_span(chunk, now);
    let session_id = session_uuid(&chunk[0].line_id);
    let mut retried = false;
    loop {
        let index_version = port.read_index().await?.map(|i| i.version);
        let commit = SessionCommit {
            session_id: session_id.clone(),
            started_at: started_at.clone(),
            actions: chunk.to_vec(),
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
    // Stop against the version the ledger actually stored, never an assumed one.
    let Some(stored) = port.read_session(&session_id).await? else {
        return Err(ReplayCause::SessionMissing(session_id));
    };
    port.commit_stop(StopCommit {
        session_id,
        expected_version: stored.version,
        stopped_at,
    })
    .await?;
    Ok(())
}

/// A session spans its own actions (earliest to latest `at`), not the replay time.
fn session_span(chunk: &[ActionRecord], now: &dyn Fn() -> UtcSeconds) -> (UtcSeconds, UtcSeconds) {
    // The fixed `YYYY-MM-DDTHH:MM:SSZ` form sorts as text.
    let ats = || chunk.iter().map(|r| &r.action.at);
    let earliest = ats().min_by(|a, b| a.as_str().cmp(b.as_str()));
    let latest = ats().max_by(|a, b| a.as_str().cmp(b.as_str()));
    (
        earliest.cloned().unwrap_or_else(now),
        latest.cloned().unwrap_or_else(now),
    )
}
