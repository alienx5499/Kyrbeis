//! Configuration tests: missing variables write nothing, the token never leaks.
//! Requirements W7.1, W7.3, W7.4.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

const URL_VAR: &str = "KYRBEIS_API_URL";
const TOKEN_VAR: &str = "KYRBEIS_API_TOKEN";
const LEDGER_VAR: &str = "AGENT_WITNESS_LEDGER_ID";

const FAKE_TOKEN: &str = "fake-token-for-test";
const FAKE_LEDGER: &str = "00000000-0000-0000-0000-00000000fa4e";

/// A local server that counts connections and drops each one at once.
struct Recorder {
    port: u16,
    count: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Recorder {
    fn start() -> Recorder {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let count = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let (c, s) = (count.clone(), stop.clone());
        let handle = thread::spawn(move || {
            while !s.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        c.fetch_add(1, Ordering::SeqCst);
                        drop(stream);
                    }
                    Err(_) => thread::sleep(Duration::from_millis(5)),
                }
            }
        });
        Recorder {
            port,
            count,
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn finish(mut self) -> usize {
        // Let any late connection arrive before counting.
        thread::sleep(Duration::from_millis(100));
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            h.join().expect("join");
        }
        self.count.load(Ordering::SeqCst)
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("witness-config-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn write_journal(dir: &Path) -> PathBuf {
    let path = dir.join("witness.local.jsonl");
    let line = format!(
        "{{\"tool\":\"fsWrite\",\"path\":\"src/lib.rs\",\"input_sha256\":\"{}\",\"output_sha256\":\"{}\",\"at\":\"2026-01-02T03:04:05Z\"}}\n",
        "a".repeat(64),
        "b".repeat(64)
    );
    std::fs::write(&path, line).expect("write journal");
    path
}

fn run_replay(dir: &Path, journal: &Path, vars: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_witness"));
    cmd.current_dir(dir).env_clear().arg("replay").arg(journal);
    for (k, v) in vars {
        cmd.env(k, v);
    }
    cmd.output().expect("run witness")
}

fn text(out: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// proves W7.3
#[test]
fn replay_without_config_writes_nothing() {
    let dir = temp_dir("missing");
    let journal = write_journal(&dir);

    // Every subset of the three variables with at least one missing, plus empty values.
    for mask in 0u8..7 {
        let rec = Recorder::start();
        let url = rec.url();
        let all = [
            (URL_VAR, url.as_str()),
            (TOKEN_VAR, FAKE_TOKEN),
            (LEDGER_VAR, FAKE_LEDGER),
        ];
        let mut vars: Vec<(&str, &str)> = Vec::new();
        let mut missing: Vec<&str> = Vec::new();
        for (i, (name, value)) in all.iter().enumerate() {
            if mask & (1 << i) != 0 {
                vars.push((name, value));
            } else {
                missing.push(name);
                // Alternate between unset and empty: both count as missing.
                if mask % 2 == 0 {
                    vars.push((name, ""));
                }
            }
        }

        let out = run_replay(&dir, &journal, &vars);
        let (stdout, stderr) = text(&out);

        assert!(!out.status.success(), "mask {mask}: expected non-zero exit");
        for name in &missing {
            assert!(
                stderr.contains(name),
                "mask {mask}: stderr must name {name}: {stderr}"
            );
        }
        for (name, value) in &vars {
            if value.is_empty() {
                continue;
            }
            assert!(
                !stdout.contains(value),
                "mask {mask}: {name} value in stdout"
            );
            assert!(
                !stderr.contains(value),
                "mask {mask}: {name} value in stderr"
            );
        }
        // The only connections that could happen are to the Api_Url; none may.
        assert_eq!(rec.finish(), 0, "mask {mask}: a request reached the server");
    }
}

// proves W7.3
#[test]
fn replay_with_nothing_set_names_all_three_variables() {
    let dir = temp_dir("none");
    let journal = write_journal(&dir);
    let out = run_replay(&dir, &journal, &[]);
    let (_, stderr) = text(&out);
    assert!(!out.status.success());
    for name in [URL_VAR, TOKEN_VAR, LEDGER_VAR] {
        assert!(stderr.contains(name), "stderr must name {name}: {stderr}");
    }
}

// proves W7.4
#[test]
fn token_never_in_output() {
    let dir = temp_dir("token");
    let journal = write_journal(&dir);
    // The server accepts and drops every connection, so the request fails.
    let rec = Recorder::start();
    let url = rec.url();

    let out = run_replay(
        &dir,
        &journal,
        &[
            (URL_VAR, url.as_str()),
            (TOKEN_VAR, FAKE_TOKEN),
            (LEDGER_VAR, FAKE_LEDGER),
        ],
    );
    let (stdout, stderr) = text(&out);
    let _ = rec.finish();

    assert!(!out.status.success(), "a failed request must exit non-zero");
    assert!(!stdout.contains(FAKE_TOKEN), "token in stdout: {stdout}");
    assert!(!stderr.contains(FAKE_TOKEN), "token in stderr: {stderr}");
}

// proves W7.4
#[test]
fn token_debug_prints_redacted() {
    let token = witness::adapters::token::Token::new(FAKE_TOKEN.to_string());
    let shown = format!("{token:?}");
    assert!(shown.contains("[redacted]"), "Debug output: {shown}");
    assert!(
        !shown.contains(FAKE_TOKEN),
        "Debug output leaked the token: {shown}"
    );
}
