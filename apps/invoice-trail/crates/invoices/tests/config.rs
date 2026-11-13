//! Configuration tests: proves I8.3-adjacent "nothing written" and I13.3, I13.4.
//!
//! API assumed from task 7.2 (not yet implemented when this file was written):
//! - `invoices::app::config::Config::from_env(&dyn Fn(&str) -> Option<String>)
//!   -> Result<Config, ConfigError>`. Unset or empty `KYRBEIS_API_URL` / `KYRBEIS_API_TOKEN`
//!   are missing. One `ConfigError` names every missing variable in its `Display`.
//!   `INVOICE_TRAIL_LEDGER_ID` is read but not required by write commands.
//! - `invoices::adapters::token::Token`: `Token::new(impl Into<String>)`, `Debug` prints
//!   `[redacted]`, no `Display`, accessor `expose(&self) -> &str`.
//! - `Config` derives `Debug` and holds a `Token`.
use invoices::adapters::token::Token;
use invoices::app::config::Config;
use invoices::app::fake::FakePort;
use invoices::app::port::{Port, Write};

const FAKE_TOKEN: &str = "test-token-not-secret";
const URL: &str = "KYRBEIS_API_URL";
const TOKEN: &str = "KYRBEIS_API_TOKEN";
const LEDGER: &str = "INVOICE_TRAIL_LEDGER_ID";

fn lookup<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
    }
}

/// What a write command does: check the config first, only then touch the Port.
async fn write_command(env: &dyn Fn(&str) -> Option<String>, port: &FakePort) -> bool {
    let Ok(_config) = Config::from_env(env) else {
        return false;
    };
    let write = Write {
        table: "invoices".into(),
        document_id: "00000000-0000-4000-8000-000000000001".into(),
        data: serde_json::json!({}),
        actor: "a".into(),
        reason: "r".into(),
        expected_version: None,
    };
    port.commit(vec![write]).await.is_ok()
}

// proves I13.3
#[tokio::test]
async fn write_without_config_writes_nothing() {
    let port = FakePort::new();

    // Nothing set: the one error names both required variables.
    let err = Config::from_env(&lookup(&[])).expect_err("missing config");
    let text = err.to_string();
    assert!(text.contains(URL), "{text}");
    assert!(text.contains(TOKEN), "{text}");
    assert!(!write_command(&lookup(&[]), &port).await);

    // URL empty, token absent, ledger id present: both named, ledger id not.
    let env = [(URL, ""), (LEDGER, "00000000-0000-4000-8000-000000000009")];
    let text = Config::from_env(&lookup(&env))
        .expect_err("missing")
        .to_string();
    assert!(text.contains(URL) && text.contains(TOKEN), "{text}");
    assert!(!text.contains(LEDGER), "{text}");
    assert!(!write_command(&lookup(&env), &port).await);

    // Only the token missing: only it is named.
    let env = [(URL, "http://localhost:1")];
    let text = Config::from_env(&lookup(&env))
        .expect_err("missing")
        .to_string();
    assert!(text.contains(TOKEN) && !text.contains(URL), "{text}");
    assert!(!write_command(&lookup(&env), &port).await);

    let calls = port.calls();
    assert_eq!(calls.total(), 0, "nothing requested: {calls:?}");
    assert_eq!(calls.writes(), 0);
    assert_eq!(port.journal_len(), 0);
}

// proves I13.4
#[test]
fn token_never_in_output() {
    let token = Token::new(FAKE_TOKEN);
    assert_eq!(format!("{token:?}"), "[redacted]");
    assert_eq!(token.expose(), FAKE_TOKEN);

    let env = [
        (URL, "http://localhost:1"),
        (TOKEN, FAKE_TOKEN),
        (LEDGER, "x"),
    ];
    let config = Config::from_env(&lookup(&env)).expect("complete config");
    let debug = format!("{config:?}");
    assert!(!debug.contains(FAKE_TOKEN), "{debug}");
    assert!(debug.contains("[redacted]"), "{debug}");

    // An error raised while the token is set must not carry it.
    let env = [(TOKEN, FAKE_TOKEN)];
    let err = Config::from_env(&lookup(&env)).expect_err("url missing");
    assert!(!format!("{err:?}").contains(FAKE_TOKEN));
    assert!(!err.to_string().contains(FAKE_TOKEN));
}
