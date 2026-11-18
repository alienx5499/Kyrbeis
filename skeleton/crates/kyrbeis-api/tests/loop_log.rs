//! T8: a failing or panicking loop pass writes one line to stderr.
use crate::support::failing::{FAIL, Flaky, PANIC};
use kyrbeis_api::backend::Backend;
use kyrbeis_api::loops::runner::{
    DIGEST_INTERVAL_SECS, LoopState, StepOutcome, anchor_job, digest_job, step,
};
use std::process::Command;
use std::sync::Arc;

const FLAG: &str = "KYRBEIS_LOOP_LOG_CHILD";

/// Runs only inside the child process started by `loop_failure_is_logged`.
#[tokio::test]
async fn loop_log_child() {
    if std::env::var(FLAG).is_err() {
        return;
    }
    let flaky = Arc::new(Flaky::new());
    let b: Arc<dyn Backend> = flaky.clone();
    flaky.set(FAIL);
    let mut st = LoopState::default();
    let out = step("digest", &mut st, 0, DIGEST_INTERVAL_SECS, || {
        digest_job(&b)
    })
    .await;
    assert_eq!(out, StepOutcome::Failed);
    flaky.set(PANIC);
    let out = step("anchor", &mut LoopState::default(), 0, 60, || {
        anchor_job(&b)
    })
    .await;
    assert_eq!(out, StepOutcome::Panicked);
}

#[test]
fn loop_failure_is_logged() {
    // proves T8.1
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["loop_log::loop_log_child", "--exact", "--nocapture"])
        .env(FLAG, "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "child failed");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("kyrbeis-api: loop "))
        .collect();
    assert_eq!(lines.len(), 2, "stderr: {stderr}");
    let failed = lines[0].strip_prefix("kyrbeis-api: loop digest failed: ");
    assert!(
        failed.is_some_and(|code| !code.is_empty() && !code.contains(' ')),
        "line: {}",
        lines[0]
    );
    assert_eq!(lines[1], "kyrbeis-api: loop anchor panicked");
    for secret in ["SELECT", "secret", "connection refused", "injected panic"] {
        assert!(!lines.iter().any(|l| l.contains(secret)), "{secret} in log");
    }
}
