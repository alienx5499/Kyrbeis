//! Replay use case against the in-memory fake Port (requirements W5.x, W2.3, W2.4, W6.8).
//! The contract these tests fix is documented in the header of `support/fake_port.rs`.

use crate::support::fake_port::FakePort;
use witness::adapters::line_json::parse_line;
use witness::adapters::repo_paths::RepoPaths;
use witness::app::port::{
    ActionRecord, LineSource, Port, PortError, RawLine, SessionCommit, SourceError,
};
use witness::app::replay::{ReplayCause, ReplayFailure, ReplayReport, exit_code, replay};
use witness::domain::ids::{action_uuid, line_id, session_uuid};
use witness::domain::{SessionState, UtcSeconds};

const NOW: &str = "2026-03-01T12:00:00Z";

pub(crate) struct VecSource(pub(crate) Vec<String>);

impl LineSource for VecSource {
    fn lines(&self) -> Result<Vec<RawLine>, SourceError> {
        Ok(self.0.iter().cloned().map(RawLine).collect())
    }
}

/// The real path check over the crate's own directory; every `src/f{i}.rs` is a plain repo path.
pub(crate) fn paths() -> RepoPaths {
    RepoPaths::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf())
}

pub(crate) fn clock() -> UtcSeconds {
    UtcSeconds::parse(NOW).unwrap()
}

/// `replay` with the real path check and line parser.
async fn run(
    port: &FakePort,
    source: &VecSource,
    now: &dyn Fn() -> UtcSeconds,
) -> Result<ReplayReport, ReplayFailure> {
    replay(port, source, &paths(), &parse_line, now).await
}

/// A valid journal line; `i` makes it unique.
fn line(i: usize) -> String {
    format!(
        r#"{{"tool":"Write","path":"src/f{i}.rs","input_sha256":"{i:064x}","output_sha256":"{:064x}","at":"2026-01-01T00:00:00Z"}}"#,
        i + 1
    )
}

pub(crate) fn lines(n: usize) -> Vec<String> {
    (0..n).map(line).collect()
}

pub(crate) fn report(read: usize, sent: usize, present: usize, invalid: usize) -> ReplayReport {
    ReplayReport {
        read,
        sent,
        present,
        invalid,
    }
}

// proves W5.3
#[tokio::test]
async fn replay_local_journal_is_idempotent() {
    let port = FakePort::new();
    let source = VecSource(lines(10));
    let first = run(&port, &source, &clock).await.unwrap();
    assert_eq!(first, report(10, 10, 0, 0));
    // 10 actions + session + index, then one stop revision.
    assert_eq!(port.revisions(), 13);
    let before = port.snapshot();
    let second = run(&port, &source, &clock).await.unwrap();
    assert_eq!(second, report(10, 0, 10, 0));
    assert_eq!(port.revisions(), 13);
    assert_eq!(port.snapshot(), before);
    assert_eq!(before.index.as_ref().unwrap().version, 0);
}

// proves W5.4
#[tokio::test]
async fn replay_skips_invalid_lines_and_counts_them() {
    let mut raw = lines(3);
    raw.insert(1, "this is not json".to_string());
    raw.insert(3, line(7).replace(&format!("{:064x}", 7), "XYZ")); // bad args hash
    let port = FakePort::new();
    let r = run(&port, &VecSource(raw), &clock).await.unwrap();
    assert_eq!(r, report(5, 3, 0, 2));
    let snap = port.snapshot();
    assert_eq!(snap.actions.len(), 3);
    assert_eq!(port.revisions(), 3 + 2 + 1);
    // Only the valid lines were stored, as their own content-derived ids.
    for i in 0..3 {
        assert!(snap.actions.contains_key(&action_uuid(line(i).as_bytes())));
    }
}

// proves W2.3, W5.1
#[tokio::test]
async fn replay_one_session_per_chunk_in_file_order() {
    let raw = lines(2500);
    let port = FakePort::new();
    let r = run(&port, &VecSource(raw.clone()), &clock).await.unwrap();
    assert_eq!(r, report(2500, 2500, 0, 0));
    let snap = port.snapshot();
    let index = snap.index.clone().unwrap();
    assert_eq!(index.sessions.len(), 3);
    assert_eq!(index.version, 2);
    // 2500 actions + 3 x (session + index write) + 3 stops.
    assert_eq!(port.revisions(), 2500 + 6 + 3);
    let sizes = [1000, 1000, 500];
    for (n, sid) in index.sessions.iter().enumerate() {
        let chunk = &raw[n * 1000..n * 1000 + sizes[n]];
        assert_eq!(*sid, session_uuid(&line_id(chunk[0].as_bytes())));
        let doc = &snap.sessions[sid];
        let expect: Vec<String> = chunk.iter().map(|l| action_uuid(l.as_bytes())).collect();
        assert_eq!(
            doc.actions, expect,
            "session {n} holds its chunk in file order"
        );
        assert_eq!(doc.state, SessionState::Stopped);
        assert_eq!(doc.version, 1, "started, then stopped");
        // every test line is stamped 2026-01-01T00:00:00Z
        assert_eq!(doc.started_at, "2026-01-01T00:00:00Z");
        assert_eq!(doc.stopped_at.as_deref(), Some("2026-01-01T00:00:00Z"));
    }
}

// proves W2.4
#[tokio::test]
async fn replay_stops_open_session_with_complete_actions() {
    let raw = lines(3);
    let port = FakePort::new();
    // A crash left a started session holding lines 0 and 1.
    let records: Vec<ActionRecord> = raw[..2]
        .iter()
        .map(|l| ActionRecord {
            id: action_uuid(l.as_bytes()),
            line_id: line_id(l.as_bytes()),
            action: parse_line(l).unwrap().into_action(),
        })
        .collect();
    let old_sid = session_uuid(&line_id(raw[0].as_bytes()));
    port.commit_session(SessionCommit {
        session_id: old_sid.clone(),
        started_at: clock(),
        actions: records,
        index_version: None,
    })
    .await
    .unwrap();
    assert_eq!(port.revisions(), 4);
    assert_eq!(
        port.snapshot().sessions[&old_sid].state,
        SessionState::Started
    );

    let r = run(&port, &VecSource(raw), &clock).await.unwrap();
    assert_eq!(r, report(3, 1, 2, 0));
    let snap = port.snapshot();
    let old = &snap.sessions[&old_sid];
    assert_eq!(old.state, SessionState::Stopped);
    assert_eq!(old.stopped_at.as_deref(), Some(NOW));
    assert_eq!(old.version, 1);
    assert_eq!(snap.index.unwrap().sessions.len(), 2);
    // 4 seeded + 1 stop of the old session + (1 action + session + index + stop).
    assert_eq!(port.revisions(), 4 + 1 + 4);
    assert!(
        snap.sessions
            .values()
            .all(|s| s.state == SessionState::Stopped)
    );
}

// proves W6.8
#[tokio::test]
async fn commit_failure_leaves_ledger_unchanged() {
    let raw = lines(3);
    let port = FakePort::new();
    run(&port, &VecSource(raw[..1].to_vec()), &clock)
        .await
        .unwrap();
    let before = port.snapshot();
    let record = |i: usize| ActionRecord {
        id: action_uuid(raw[i].as_bytes()),
        line_id: line_id(raw[i].as_bytes()),
        action: parse_line(&raw[i]).unwrap().into_action(),
    };
    let commit = |sid: &str, ids: &[usize], index_version| SessionCommit {
        session_id: sid.to_string(),
        started_at: clock(),
        actions: ids.iter().map(|&i| record(i)).collect(),
        index_version,
    };
    // Stale index version: new action 1 must not be written.
    let stale = port.commit_session(commit("s-stale", &[1], Some(99))).await;
    assert_eq!(stale, Err(PortError::Conflict));
    assert_eq!(port.snapshot(), before);
    // Missing index version while an index exists.
    let missing = port.commit_session(commit("s-none", &[1], None)).await;
    assert_eq!(missing, Err(PortError::Conflict));
    assert_eq!(port.snapshot(), before);
    // Create-only: action 0 exists, so action 1 in the same block must not land either.
    let dup = port.commit_session(commit("s-dup", &[1, 0], Some(1))).await;
    assert_eq!(dup, Err(PortError::Conflict));
    assert_eq!(port.snapshot(), before);
    // Session create-only.
    let sid = before.index.as_ref().unwrap().sessions[0].clone();
    let again = port.commit_session(commit(&sid, &[1], Some(1))).await;
    assert_eq!(again, Err(PortError::Conflict));
    assert_eq!(port.snapshot(), before);
    // Injected failure during replay: first chunk stays, second chunk leaves nothing.
    let port = FakePort::new();
    port.fail_session_commits_after(1, PortError::Unreachable);
    let err = run(&port, &VecSource(lines(1500)), &clock)
        .await
        .unwrap_err();
    assert_eq!(err.cause, ReplayCause::Port(PortError::Unreachable));
    let snap = port.snapshot();
    assert_eq!(snap.index.unwrap().sessions.len(), 1);
    assert_eq!(snap.actions.len(), 1000);
    assert_eq!(port.revisions(), 1000 + 2 + 1);
}

// proves W5.5
#[tokio::test]
async fn replay_prints_report_and_exits_zero() {
    let mut raw = lines(4);
    raw.push("garbage".to_string());
    let port = FakePort::new();
    run(&port, &VecSource(raw[..2].to_vec()), &clock)
        .await
        .unwrap();
    let result = run(&port, &VecSource(raw), &clock).await;
    assert_eq!(exit_code(&result), 0);
    let r = result.unwrap();
    assert_eq!(r, report(5, 2, 2, 1));
    assert_eq!(
        r.render(),
        "Lines read: 5\nSent: 2\nAlready present: 2\nInvalid: 1\n"
    );
}

// proves W5.6
#[tokio::test]
async fn replay_error_prints_partial_report() {
    let port = FakePort::new();
    port.fail_session_commits_after(1, PortError::Rejected("bad_request".to_string()));
    let result = run(&port, &VecSource(lines(2500)), &clock).await;
    assert_ne!(exit_code(&result), 0);
    let failure = result.unwrap_err();
    assert_eq!(failure.report, report(2500, 1000, 0, 0));
    let text = failure.render();
    assert!(
        text.starts_with("replay failed: ledger rejected: bad_request\n"),
        "{text}"
    );
    assert!(text.ends_with("Lines read: 2500\nSent: 1000\nAlready present: 0\nInvalid: 0\n"));
    // An unreachable ledger on the very first block sends nothing.
    let port = FakePort::new();
    port.fail_session_commits_after(0, PortError::Unreachable);
    let failure = run(&port, &VecSource(lines(5)), &clock).await.unwrap_err();
    assert_eq!(failure.report, report(5, 0, 0, 0));
    assert!(failure.render().contains("ledger unreachable"));
    assert_eq!(port.revisions(), 0);
}
