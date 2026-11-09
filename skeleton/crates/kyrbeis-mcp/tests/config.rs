// proves MCP-1.1: the MCP config needs the API URL and never shows the token.
use kyrbeis_mcp::client::ApiClient;
use kyrbeis_mcp::config::Config;

#[test]
fn config_requires_url_and_redacts_token() {
    let missing = Config::from_lookup(|_| None);
    assert!(missing.is_err());
    let blank = Config::from_lookup(|k| (k == "KYRBEIS_API_URL").then(String::new));
    assert!(blank.is_err(), "an empty URL counts as missing");
    let cfg = Config::from_lookup(|k| match k {
        "KYRBEIS_API_URL" => Some("http://127.0.0.1:1".to_string()),
        "KYRBEIS_API_TOKEN" => Some("placeholder-secret-token".to_string()),
        _ => None,
    })
    .expect("config");
    let shown = format!("{cfg:?}");
    assert!(!shown.contains("placeholder-secret-token"), "{shown}");
    assert!(shown.contains("[redacted]"), "{shown}");
    let client = ApiClient::new(&cfg).expect("client");
    assert!(!format!("{client:?}").contains("placeholder-secret-token"));
}
