//! The one route table (design D3): it drives the router and the OpenAPI
//! document. `write` selects the authorization layer (API-4, API-1.6);
//! `revalidate` marks ledger data reads, which get an ETag and `no-cache`.
use super::{blocks, digests, documents, head, health, ledgers, proofs, verify};
use crate::http::state::AppState;
use crate::sandbox::create_sandbox;
use axum::http::Method;
use axum::routing::{MethodRouter, get, post};

pub struct RouteDef {
    pub method: Method,
    pub path: &'static str,
    pub write: bool,
    pub revalidate: bool,
    pub summary: &'static str,
    pub handler: MethodRouter<AppState>,
}

fn read(path: &'static str, summary: &'static str, handler: MethodRouter<AppState>) -> RouteDef {
    RouteDef {
        method: Method::GET,
        path,
        write: false,
        revalidate: false,
        summary,
        handler,
    }
}

fn write(path: &'static str, summary: &'static str, handler: MethodRouter<AppState>) -> RouteDef {
    RouteDef {
        method: Method::POST,
        path,
        write: true,
        revalidate: false,
        summary,
        handler,
    }
}

/// A GET of ledger data: clients may keep it but must revalidate every time.
fn ledger_read(
    path: &'static str,
    summary: &'static str,
    handler: MethodRouter<AppState>,
) -> RouteDef {
    RouteDef {
        revalidate: true,
        ..read(path, summary, handler)
    }
}

/// A POST that needs no write token. NFR-1.6: `POST /sandbox` is the one
/// documented exception to API-1.6 (POST routes are writes).
fn public_post(
    path: &'static str,
    summary: &'static str,
    handler: MethodRouter<AppState>,
) -> RouteDef {
    RouteDef {
        method: Method::POST,
        path,
        write: false,
        revalidate: false,
        summary,
        handler,
    }
}
pub fn route_table() -> Vec<RouteDef> {
    vec![
        write("/ledgers", "Create a ledger", post(ledgers::create_ledger)),
        write(
            "/ledgers/{l}/tables",
            "Create a table",
            post(ledgers::create_table),
        ),
        write(
            "/ledgers/{l}/blocks",
            "Commit a block of writes",
            post(blocks::commit_block),
        ),
        write(
            "/ledgers/{l}/digests",
            "Issue a digest",
            post(digests::issue_digest),
        ),
        ledger_read(
            "/ledgers/{l}/digests",
            "List digests",
            get(digests::list_digests),
        ),
        ledger_read(
            "/ledgers/{l}/documents/{t}/{id}",
            "Get the current revision",
            get(documents::get_document),
        ),
        read(
            "/ledgers/{l}/documents/{t}/{id}/head",
            "Get the newest revision at a digest, with its proof",
            get(head::get_head),
        ),
        ledger_read(
            "/ledgers/{l}/documents/{t}/{id}/history",
            "Get every revision",
            get(documents::get_history),
        ),
        ledger_read(
            "/ledgers/{l}/proofs/inclusion",
            "Prove a revision is in the journal",
            get(proofs::inclusion),
        ),
        ledger_read(
            "/ledgers/{l}/proofs/consistency",
            "Prove a digest extends an earlier one",
            get(proofs::consistency),
        ),
        read(
            "/ledgers/{l}/anchors/{digest_id}",
            "Get the anchor of a digest",
            get(verify::anchor),
        ),
        read(
            "/ledgers/{l}/verify",
            "Verify the ledger",
            get(verify::verify),
        ),
        public_post(
            "/sandbox",
            "Create a throwaway sandbox ledger",
            post(create_sandbox),
        ),
        read("/health", "Health check", get(health::health)),
        read("/openapi.json", "OpenAPI document", get(health::openapi)),
    ]
}
