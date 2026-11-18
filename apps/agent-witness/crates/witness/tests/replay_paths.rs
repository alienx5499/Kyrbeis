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
