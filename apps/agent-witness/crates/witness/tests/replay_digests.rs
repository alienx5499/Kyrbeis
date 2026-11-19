//! Replay asks for a digest after every second session and after the last one, so a long
//! journal leaves digests made at several points in its history.

use crate::replay::{VecSource, clock, lines, paths, report};
use crate::support::fake_port::FakePort;
use witness::adapters::line_json::parse_line;
use witness::app::replay::replay;

#[tokio::test]
async fn digest_follows_every_second_session_and_the_last() {
    // 2500 Lines: sessions of 1000, 1000 and 500; each adds its actions, session, index and stop.
    let port = FakePort::new();
    let source = VecSource(lines(2500));
    let r = replay(&port, &source, &paths(), &parse_line, &clock)
        .await
        .unwrap();
    assert_eq!(r, report(2500, 2500, 0, 0));
    assert_eq!(port.digests(), vec![2 * 1003, 2 * 1003 + 503]);
}

#[tokio::test]
async fn one_session_gets_one_digest_and_a_rerun_none() {
    let port = FakePort::new();
    let source = VecSource(lines(10));
    replay(&port, &source, &paths(), &parse_line, &clock)
        .await
        .unwrap();
    assert_eq!(port.digests(), vec![13]);
    let again = replay(&port, &source, &paths(), &parse_line, &clock)
        .await
        .unwrap();
    assert_eq!(again, report(10, 0, 10, 0));
    assert_eq!(port.digests(), vec![13], "nothing new, no digest");
}

#[tokio::test]
async fn a_digest_already_covering_the_size_is_not_a_failure() {
    let port = FakePort::new();
    port.digest_loop_wins();
    let r = replay(
        &port,
        &VecSource(lines(2500)),
        &paths(),
        &parse_line,
        &clock,
    )
    .await;
    assert_eq!(r, Ok(report(2500, 2500, 0, 0)));
    assert!(
        port.digests().is_empty(),
        "the loop's digests cover every size"
    );
}
