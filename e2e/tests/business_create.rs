// proves K3.4: `invoices business create` against the real router, memory backend.
use invoices::adapters::http_port::HttpPort;
use invoices::app::business::create_business;
use invoices::app::token::Token;
use invoices::domain::gstin::Gstin;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use serde_json::{Value, json};
use std::sync::Arc;

const TOKEN: &str = "placeholder-write-token";

/// Serve the real router on a free local port; returns its base URL.
async fn serve() -> String {
    let app = router(
        Arc::new(MemoryWiring::new()),
        &HttpConfig {
            token: Some(TOKEN.into()),
            cors_origins: vec![],
            trusted_proxy: false,
            sandbox_proxy_key: None,
        },
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    base
}

#[tokio::test]
async fn business_create_makes_ledger_and_tables() {
    let base = serve().await;
    // First run: no INVOICE_TRAIL_LEDGER_ID is configured, as in the CLI.
    let port = HttpPort::new(&base, Some(Token::new(TOKEN)), None);
    let gstin = Gstin::parse("27AAAAA0000A1Z5").expect("gstin");

    let id = create_business(&port, &gstin)
        .await
        .expect("create business");

    let client = reqwest::Client::new();
    for table in ["invoices", "index"] {
        let resp = client
            .post(format!("{base}/ledgers/{id}/tables"))
            .bearer_auth(TOKEN)
            .json(&json!({ "name": table }))
            .send()
            .await
            .expect("post");
        assert_eq!(resp.status().as_u16(), 409, "{table} must already exist");
        let body: Value = resp.json().await.expect("json");
        assert_eq!(body["error"], "table_exists", "{table}");
    }
}
