//! T3: the one secret type never prints, alone or inside `Config` or `HttpPort`.
use witness::adapters::http_port::HttpPort;
use witness::app::config::{API_TOKEN_VAR, API_URL_VAR, Config, LEDGER_ID_VAR, Secret};

/// Obviously fake; parts are checked too, so a prefix or tail leak fails.
const FAKE: &str = "fake-secret-value-zq81";

fn shown(value: &dyn std::fmt::Debug) -> [String; 2] {
    [format!("{value:?}"), format!("{value:#?}")]
}

fn assert_hidden(what: &str, outputs: &[String; 2]) {
    let parts = [FAKE, "fake-secret", "secret-value", "value-zq81", "zq81"];
    for out in outputs {
        for part in parts {
            assert!(!out.contains(part), "{what} printed {part:?}: {out}");
        }
    }
}

// proves T3.3
#[test]
fn token_never_prints() {
    let secret = Secret::new(FAKE.to_string());
    assert_hidden("Secret", &shown(&secret));

    let env = |name: &str| match name {
        API_URL_VAR => Some("http://localhost:1".to_string()),
        API_TOKEN_VAR => Some(FAKE.to_string()),
        LEDGER_ID_VAR => Some("x".to_string()),
        _ => None,
    };
    let config = Config::from_env(env).expect("complete config");
    assert_hidden("Config", &shown(&config));

    let port = HttpPort::new("http://localhost:1", secret, Some("ledger".to_string()));
    assert_hidden("HttpPort", &shown(&port));
}
