//! T3: the one `Token` type never prints, alone or inside `Config` or `HttpPort`.
use invoices::adapters::http_port::HttpPort;
use invoices::app::config::Config;
use invoices::app::token::Token;

const URL_VAR: &str = "KYRBEIS_API_URL";
const TOKEN_VAR: &str = "KYRBEIS_API_TOKEN";
const LEDGER_VAR: &str = "INVOICE_TRAIL_LEDGER_ID";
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
    let token = Token::new(FAKE);
    assert_hidden("Token", &shown(&token));

    let env = |name: &str| match name {
        URL_VAR => Some("http://localhost:1".to_string()),
        TOKEN_VAR => Some(FAKE.to_string()),
        LEDGER_VAR => Some("x".to_string()),
        _ => None,
    };
    let config = Config::from_env(&env).expect("complete config");
    assert_hidden("Config", &shown(&config));

    let port = HttpPort::new("http://localhost:1", Some(token), Some("ledger"));
    assert_hidden("HttpPort", &shown(&port));
}
