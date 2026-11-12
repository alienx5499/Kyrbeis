//! Session life cycle: W2.1, W2.2.

use witness::domain::{
    AgentAction, AgentSession, Hash64, PathField, SessionError, SessionState, Status, UtcSeconds,
};

fn at(s: &str) -> UtcSeconds {
    UtcSeconds::parse(s).expect("valid UTC seconds")
}

fn action(tool: &str, hash_char: char, when: &str) -> AgentAction {
    let hash = |c: char| Hash64::parse(&c.to_string().repeat(64)).expect("valid hash");
    AgentAction {
        tool: tool.to_string(),
        path: PathField::Repo("src/lib.rs".to_string()),
        args_hash: hash(hash_char),
        result_hash: hash('f'),
        status: Status::Recorded,
        at: at(when),
    }
}

// proves W2.1
#[test]
fn session_only_moves_started_to_stopped() {
    let mut session = AgentSession::start(at("2026-10-31T23:59:00Z"));
    assert_eq!(session.state(), SessionState::Started);

    session
        .stop(at("2026-10-31T23:59:30Z"))
        .expect("started -> stopped");
    assert_eq!(session.state(), SessionState::Stopped);

    // No other transition exists: a second stop is an error and the state stays stopped.
    assert!(session.stop(at("2026-10-31T23:59:59Z")).is_err());
    assert_eq!(session.state(), SessionState::Stopped);
}

// proves W2.2
#[test]
fn action_after_stop_rejected() {
    let mut session = AgentSession::start(at("2026-10-31T23:59:00Z"));
    session
        .record(action("shell", 'a', "2026-10-31T23:59:10Z"))
        .expect("record while started");
    session.stop(at("2026-10-31T23:59:30Z")).expect("stop");

    let result = session.record(action("shell", 'b', "2026-10-31T23:59:40Z"));
    assert_eq!(result, Err(SessionError::SessionStopped));

    // Nothing was added by the rejected record.
    let recorded = session.actions();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0], action("shell", 'a', "2026-10-31T23:59:10Z"));
}
