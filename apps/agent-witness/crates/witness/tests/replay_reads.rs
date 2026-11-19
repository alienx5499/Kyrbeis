//! Replay finds Lines already stored by reading the index and its sessions once, not by asking
//! for each action; and a session that vanishes right after its commit is our own fault report,
//! not a ledger refusal.

use crate::replay::{VecSource, clock, lines, paths, report};
use crate::support::fake_port::FakePort;
use witness::adapters::line_json::parse_line;
use witness::app::port::{
    DigestOutcome, IndexDoc, LedgerId, Port, PortError, SessionCommit, SessionDoc, StopCommit,
    Table,
};
use witness::app::replay::{ReplayCause, replay};

#[tokio::test]
async fn rerun_reads_index_and_sessions_not_every_action() {
    let port = FakePort::new();
    let source = VecSource(lines(2500));
    replay(&port, &source, &paths(), &parse_line, &clock)
        .await
        .unwrap();
    assert_eq!(
        port.has_action_calls(),
        0,
        "a fresh ledger needs no per-line check"
    );

    let before = port.document_reads();
    let again = replay(&port, &source, &paths(), &parse_line, &clock)
        .await
        .unwrap();
    assert_eq!(again, report(2500, 0, 2500, 0));
    assert_eq!(port.has_action_calls(), 0);
    // One index read plus one read per indexed session (three of them).
    assert_eq!(port.document_reads() - before, 1 + 3);
}

#[tokio::test]
async fn partial_rerun_sends_only_the_new_lines() {
    let port = FakePort::new();
    let all = lines(1500);
    replay(
        &port,
        &VecSource(all[..1200].to_vec()),
        &paths(),
        &parse_line,
        &clock,
    )
    .await
    .unwrap();
    let r = replay(&port, &VecSource(all), &paths(), &parse_line, &clock)
        .await
        .unwrap();
    assert_eq!(r, report(1500, 300, 1200, 0));
    assert_eq!(port.snapshot().actions.len(), 1500);
}

/// The fake ledger, except a session can never be read back.
struct SessionsVanish(FakePort);

impl Port for SessionsVanish {
    async fn create_ledger(&self) -> Result<LedgerId, PortError> {
        self.0.create_ledger().await
    }
    async fn create_table(&self, l: &LedgerId, t: Table) -> Result<(), PortError> {
        self.0.create_table(l, t).await
    }
    async fn has_action(&self, id: &str) -> Result<bool, PortError> {
        self.0.has_action(id).await
    }
    async fn read_index(&self) -> Result<Option<IndexDoc>, PortError> {
        self.0.read_index().await
    }
    async fn read_session(&self, _id: &str) -> Result<Option<SessionDoc>, PortError> {
        Ok(None)
    }
    async fn commit_session(&self, c: SessionCommit) -> Result<(), PortError> {
        self.0.commit_session(c).await
    }
    async fn commit_stop(&self, s: StopCommit) -> Result<(), PortError> {
        self.0.commit_stop(s).await
    }
    async fn issue_digest(&self) -> Result<DigestOutcome, PortError> {
        self.0.issue_digest().await
    }
}

#[tokio::test]
async fn a_session_missing_after_commit_is_not_reported_as_a_ledger_refusal() {
    let port = SessionsVanish(FakePort::new());
    let failure = replay(&port, &VecSource(lines(3)), &paths(), &parse_line, &clock)
        .await
        .unwrap_err();
    assert!(matches!(failure.cause, ReplayCause::SessionMissing(_)));
    let text = failure.render();
    assert!(!text.contains("ledger rejected"), "{text}");
    assert!(text.contains("session"), "{text}");
}
