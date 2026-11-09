//! `kyrbeis-mcp`: an MCP stdio server over the Kyrbeis HTTP API. Reads
//! `KYRBEIS_API_URL` (required) and `KYRBEIS_API_TOKEN` (for `record_fact`).
//! Stdout carries the protocol, so diagnostics go to stderr and never include
//! the token.
use kyrbeis_mcp::client::ApiClient;
use kyrbeis_mcp::config::Config;
use kyrbeis_mcp::tools::KyrbeisTools;
use rmcp::ServiceExt;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let config = match Config::from_lookup(|k| std::env::var(k).ok()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kyrbeis-mcp: {e}");
            return ExitCode::from(2);
        }
    };
    let client = match ApiClient::new(&config) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kyrbeis-mcp: {e}");
            return ExitCode::from(2);
        }
    };
    let service = match KyrbeisTools::new(client)
        .serve(rmcp::transport::stdio())
        .await
    {
        Ok(s) => s,
        Err(_) => {
            eprintln!("kyrbeis-mcp: could not start the MCP server");
            return ExitCode::FAILURE;
        }
    };
    match service.waiting().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
