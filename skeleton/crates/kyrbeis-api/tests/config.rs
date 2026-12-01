// proves CFG-1.1, CFG-1.2, CFG-1.3, CFG-1.4, CFG-1.5, CFG-1.6
use kyrbeis_api::config::{Config, ConfigError, MirrorConfig};
use std::collections::HashMap;
use std::path::PathBuf;

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |k| map.get(k).cloned()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

const VARS: [&str; 14] = [
    "DATABASE_URL",
    "KYRBEIS_API_TOKEN",
    "KYRBEIS_CONSOLE_ORIGINS",
    "KYRBEIS_MIRROR_DIR",
    "KYRBEIS_MIRROR_REPO",
    "KYRBEIS_MIRROR_TOKEN",
    "KYRBEIS_HEADERS_URL_A",
    "KYRBEIS_HEADERS_URL_B",
    "KYRBEIS_API_URL",
    "KYRBEIS_API_ADDR",
    "KYRBEIS_SANDBOX_DATABASE_URL",
    "AGENT_WITNESS_LEDGER_ID",
    "KYRBEIS_TRUSTED_PROXY",
    "KYRBEIS_HOME_URL",
];

#[test]
fn defaults_header_urls_to_the_two_public_sources() {
    let cfg = Config::from_lookup(lookup(&[("KYRBEIS_MIRROR_DIR", "/m")])).unwrap();
    assert_eq!(cfg.headers_url_a, "https://mempool.space");
    assert_eq!(cfg.headers_url_b, "https://blockstream.info");
    assert_eq!(cfg.token, None);
    assert!(cfg.console_origins.is_empty());
    assert_eq!(cfg.listen_addr, "0.0.0.0:8080");
}

#[test]
fn reads_every_variable_from_the_lookup() {
    let cfg = Config::from_lookup(lookup(&[
        ("DATABASE_URL", "db-url-value"),
        ("KYRBEIS_API_TOKEN", "t"),
        ("KYRBEIS_CONSOLE_ORIGINS", "http://a.test, http://b.test,,"),
        ("KYRBEIS_MIRROR_REPO", "https://git.test/r.git"),
        ("KYRBEIS_MIRROR_TOKEN", "mt"),
        ("KYRBEIS_HEADERS_URL_A", "http://h1.test"),
        ("KYRBEIS_HEADERS_URL_B", "http://h2.test"),
        ("KYRBEIS_API_ADDR", "127.0.0.1:9090"),
    ]))
    .unwrap();
    assert_eq!(cfg.listen_addr, "127.0.0.1:9090");
    assert_eq!(cfg.database_url.as_deref(), Some("db-url-value"));
    assert_eq!(cfg.token.as_deref(), Some("t"));
    assert_eq!(cfg.console_origins, ["http://a.test", "http://b.test"]);
    assert_eq!(cfg.headers_url_a, "http://h1.test");
    assert_eq!(cfg.headers_url_b, "http://h2.test");
    assert!(matches!(cfg.mirror, MirrorConfig::Git { .. }));
}

// proves H5.1, H5.2
#[test]
fn trusted_proxy_is_true_only_for_exactly_one() {
    for (value, want) in [
        (None, false),
        (Some(""), false),
        (Some("0"), false),
        (Some("true"), false),
        (Some(" 1"), false),
        (Some("11"), false),
        (Some("1"), true),
    ] {
        let mut pairs = vec![("KYRBEIS_MIRROR_DIR", "/m")];
        if let Some(v) = value {
            pairs.push(("KYRBEIS_TRUSTED_PROXY", v));
        }
        let cfg = Config::from_lookup(lookup(&pairs)).unwrap();
        assert_eq!(cfg.trusted_proxy, want, "value {value:?}");
    }
}

#[test]
fn empty_values_count_as_unset() {
    let cfg = Config::from_lookup(lookup(&[
        ("KYRBEIS_API_TOKEN", ""),
        ("KYRBEIS_MIRROR_DIR", "/m"),
        ("KYRBEIS_HEADERS_URL_A", ""),
    ]))
    .unwrap();
    assert_eq!(cfg.token, None);
    assert_eq!(cfg.headers_url_a, "https://mempool.space");
}

#[test]
fn refuses_when_no_mirror_is_configured() {
    let err = Config::from_lookup(lookup(&[])).unwrap_err();
    assert!(matches!(err, ConfigError::NoMirror));
}

#[test]
fn refuses_mirror_repo_without_token() {
    let err = Config::from_lookup(lookup(&[
        ("KYRBEIS_MIRROR_REPO", "https://secret-host.test/r.git"),
        ("KYRBEIS_MIRROR_TOKEN", ""),
    ]))
    .unwrap_err();
    assert!(matches!(err, ConfigError::MissingMirrorToken));
    let text = err.to_string();
    assert!(text.contains("KYRBEIS_MIRROR_TOKEN"));
    assert!(!text.contains("secret-host"));
}

#[test]
fn debug_output_redacts_secrets() {
    let cfg = Config::from_lookup(lookup(&[
        ("DATABASE_URL", "db-url-secret-dbpass"),
        ("KYRBEIS_API_TOKEN", "write-token-value"),
        ("KYRBEIS_MIRROR_REPO", "https://git.test/r.git"),
        ("KYRBEIS_MIRROR_TOKEN", "mirror-token-value"),
        ("KYRBEIS_SANDBOX_DATABASE_URL", "sandbox-url-secret-sbpass"),
    ]))
    .unwrap();
    let shown = format!("{cfg:?} {:?}", cfg.mirror);
    for secret in [
        "dbpass",
        "write-token-value",
        "mirror-token-value",
        "sbpass",
    ] {
        assert!(!shown.contains(secret), "leaked {secret}");
    }
    assert!(shown.contains("[redacted]"));
}

#[test]
fn env_example_lists_every_variable_with_an_empty_value() {
    let text = std::fs::read_to_string(root().join(".env.example")).unwrap();
    for var in VARS {
        assert!(
            text.lines().any(|l| l.trim() == format!("{var}=")),
            "{var} missing or not empty"
        );
    }
}

#[test]
fn mcp_json_registers_kyrbeis_with_only_variable_references() {
    let text = std::fs::read_to_string(root().join(".kiro/settings/mcp.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let server = &json["mcpServers"]["kyrbeis"];
    assert_eq!(server["command"], "cargo");
    assert_eq!(
        server["args"],
        serde_json::json!(["run", "-q", "-p", "kyrbeis-mcp"])
    );
    let env = server["env"].as_object().unwrap();
    assert_eq!(env.len(), 2);
    for (name, value) in env {
        assert_eq!(value.as_str().unwrap(), format!("${{{name}}}"));
    }
    assert!(env.contains_key("KYRBEIS_API_URL") && env.contains_key("KYRBEIS_API_TOKEN"));
}

#[test]
fn sandbox_proxy_key_needs_at_least_32_bytes() {
    let long = "k".repeat(32);
    for (value, want) in [
        (None, None),
        (Some(""), None),
        (Some(&long[..31]), None),
        (Some(long.as_str()), Some(long.clone())),
    ] {
        let mut pairs = vec![("KYRBEIS_MIRROR_DIR", "/m")];
        if let Some(v) = value {
            pairs.push(("KYRBEIS_SANDBOX_PROXY_KEY", v));
        }
        let cfg = Config::from_lookup(lookup(&pairs)).unwrap();
        assert_eq!(
            cfg.sandbox_proxy_key,
            want,
            "length {:?}",
            value.map(str::len)
        );
    }
}

#[test]
fn debug_output_redacts_the_sandbox_proxy_key() {
    let key = "proxy-key-value-0123456789abcdef";
    let cfg = Config::from_lookup(lookup(&[
        ("KYRBEIS_MIRROR_DIR", "/m"),
        ("KYRBEIS_SANDBOX_PROXY_KEY", key),
    ]))
    .unwrap();
    let shown = format!("{cfg:?}");
    assert!(!shown.contains(key), "leaked the proxy key");
    assert!(shown.contains("sandbox_proxy_key: Some(\"[redacted]\")"));
}

#[test]
fn home_url_must_be_an_absolute_https_address() {
    let mut base = vec![("KYRBEIS_MIRROR_DIR", "/tmp/m")];
    assert_eq!(Config::from_lookup(lookup(&base)).unwrap().home_url, None);
    base.push(("KYRBEIS_HOME_URL", "kyrbeis.vercel.app"));
    assert_eq!(Config::from_lookup(lookup(&base)).unwrap().home_url, None);
    base.pop();
    base.push(("KYRBEIS_HOME_URL", "https://kyrbeis.vercel.app"));
    assert_eq!(
        Config::from_lookup(lookup(&base))
            .unwrap()
            .home_url
            .as_deref(),
        Some("https://kyrbeis.vercel.app")
    );
}
