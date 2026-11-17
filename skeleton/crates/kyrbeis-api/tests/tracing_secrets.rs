// proves H9.1 (CFG-1.5)
use kyrbeis_api::compose;
use kyrbeis_api::config::Config;
use std::collections::HashMap;
use std::fmt::Debug;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

// Obviously fake values on a reserved host.
const DB_PASS: &str = "fake-db-pass-31";
const TOKEN: &str = "fake-write-token-47";
const MIRROR_TOKEN: &str = "fake-mirror-token-59";
const SECRETS: [&str; 3] = [DB_PASS, TOKEN, MIRROR_TOKEN];

fn db_url() -> String {
    let (scheme, user, host) = ("postgres", "fakeuser", "db.example");
    format!("{scheme}://{user}:{DB_PASS}@{host}/kyrbeis")
}

/// Records every event message and field of everything logged.
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<String>>);

impl Visit for Capture {
    fn record_debug(&mut self, f: &Field, v: &dyn Debug) {
        let mut out = self.0.lock().unwrap();
        out.push_str(&format!("{}={v:?} ", f.name()));
    }
}

impl Subscriber for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, e: &Event<'_>) {
        e.record(&mut self.clone());
    }
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

fn leaks(output: &str) -> Vec<&'static str> {
    SECRETS.into_iter().filter(|s| output.contains(s)).collect()
}

fn lookup(pairs: &[(&str, String)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect();
    move |k| map.get(k).cloned()
}

fn s(v: &str) -> String {
    v.to_string()
}

#[test]
fn capture_catches_a_secret_in_a_warn_field() {
    let cap = Capture::default();
    tracing::subscriber::with_default(cap.clone(), || {
        tracing::warn!(url = db_url(), "scratch");
    });
    let out = cap.0.lock().unwrap().clone();
    assert_eq!(leaks(&out), vec![DB_PASS]);
}

#[test]
fn config_secrets_never_in_tracing_output() {
    let cap = Capture::default();
    tracing::subscriber::with_default(cap.clone(), || {
        let cfg = Config::from_lookup(lookup(&[
            ("DATABASE_URL", db_url()),
            ("KYRBEIS_API_TOKEN", s(TOKEN)),
            ("KYRBEIS_SANDBOX_DATABASE_URL", db_url()),
            ("KYRBEIS_MIRROR_REPO", s("https://mirror.example/r")),
            ("KYRBEIS_MIRROR_TOKEN", s(MIRROR_TOKEN)),
        ]))
        .unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let none = Config {
            database_url: None,
            ..cfg.clone()
        };
        let _ = rt.block_on(compose::build(&none));
        // Debug and error text are what a log line would carry.
        tracing::info!(config = ?cfg, "loaded");
        let bad = Config::from_lookup(lookup(&[("KYRBEIS_MIRROR_REPO", s("https://m.example"))]));
        tracing::info!(error = %bad.unwrap_err(), "refused");
    });
    let out = cap.0.lock().unwrap().clone();
    assert!(out.contains("loaded"), "capture saw nothing: {out}");
    assert_eq!(leaks(&out), Vec::<&str>::new(), "tracing output: {out}");
}

#[test]
fn binary_stderr_has_no_secret_on_bad_config() {
    let base = [("DATABASE_URL", db_url()), ("KYRBEIS_API_TOKEN", s(TOKEN))];
    let mut repo_no_token = base.to_vec();
    repo_no_token.push(("KYRBEIS_MIRROR_REPO", s("https://mirror.example/r")));
    for env in [base.to_vec(), repo_no_token] {
        let out = Command::new(env!("CARGO_BIN_EXE_kyrbeis-api"))
            .env_clear()
            .envs(env)
            .output()
            .unwrap();
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stderr.contains("kyrbeis-api:"), "stderr: {stderr}");
        assert_eq!(leaks(&stderr), Vec::<&str>::new());
        assert_eq!(leaks(&stdout), Vec::<&str>::new());
    }
}
