//! Replay re-checks every journal path before publishing it (T2.1, T2.2).

use crate::replay::{VecSource, clock, paths, report};
use crate::support::fake_port::FakePort;
use witness::adapters::line_json::parse_line;
use witness::app::replay::replay;
use witness::domain::PathField;
use witness::domain::ids::action_uuid;

// proves T2.1, T2.2
#[tokio::test]
async fn reader_rechecks_every_path() {
    let secret = r#"{"tool":"Write","path":"config/.env.production","input_sha256":"00000000000000000000000000000000000000000000000000000000000000aa","output_sha256":"00000000000000000000000000000000000000000000000000000000000000bb","at":"2026-01-01T00:00:00Z"}"#;
    let outside = secret.replace("config/.env.production", "/opt/other/project/notes.txt");
    let port = FakePort::new();
    let r = replay(
        &port,
        &VecSource(vec![secret.into(), outside]),
        &paths(),
        &parse_line,
        &clock,
    )
    .await
    .unwrap();
    assert_eq!(r, report(2, 2, 0, 0));
    let actions = port.snapshot().actions;
    let paths_seen: Vec<PathField> = actions.values().map(|a| a.action.path.clone()).collect();
    assert!(paths_seen.contains(&PathField::Redacted), "{paths_seen:?}");
    assert!(
        paths_seen.contains(&PathField::OutsideRepo),
        "{paths_seen:?}"
    );
    assert!(
        paths_seen.iter().all(|p| !matches!(p, PathField::Repo(_))),
        "a raw path was published: {paths_seen:?}"
    );
    assert!(actions.contains_key(&action_uuid(secret.as_bytes())));
}

// A replayed session spans its own actions, not the time the replay ran.
#[tokio::test]
async fn replayed_session_spans_its_own_action_times() {
    let line = |n: u8, at: &str| {
        format!(
            r#"{{"tool":"Write","path":"src/f{n}.rs","input_sha256":"{n:064x}","output_sha256":"{:064x}","at":"{at}"}}"#,
            n + 100
        )
    };
    let raw = vec![
        line(1, "2026-10-31T11:07:41Z"),
        line(2, "2026-10-31T11:07:32Z"),
        line(3, "2026-10-31T12:30:05Z"),
    ];
    let port = FakePort::new();
    replay(&port, &VecSource(raw), &paths(), &parse_line, &clock)
        .await
        .unwrap();
    let snap = port.snapshot();
    let doc = snap.sessions.values().next().expect("one session");
    assert_eq!(doc.started_at, "2026-10-31T11:07:32Z");
    assert_eq!(doc.stopped_at.as_deref(), Some("2026-10-31T12:30:05Z"));
}
