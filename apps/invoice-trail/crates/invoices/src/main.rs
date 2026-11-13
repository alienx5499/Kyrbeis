//! The `invoices` binary and its composition root: the only place adapters are built.
#![deny(clippy::float_arithmetic)]

mod cli;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cli::{Command, Parsed};
use invoices::adapters::http_port::HttpPort;
use invoices::adapters::input::{
    financial_year_from_start, read_credit_note_file, read_invoice_file,
};
use invoices::adapters::token::Token;
use invoices::app::business::create_business;
use invoices::app::cancel::cancel_invoice;
use invoices::app::config::Config;
use invoices::app::credit_note::issue_credit_note;
use invoices::app::digest::issue_covering_digest;
use invoices::app::edit::edit_invoice;
use invoices::app::export::{export_invoice, newest_seq};
use invoices::app::issue::{InvoiceId, issue_invoice};
use invoices::app::seed::seed;
use invoices::domain::fy::FinancialYear;
use invoices::domain::gstin::Gstin;
use invoices::domain::ids::invoice_id;
use invoices::domain::number::InvoiceNumber;

const URL_VAR: &str = "KYRBEIS_API_URL";
const TOKEN_VAR: &str = "KYRBEIS_API_TOKEN";
const LEDGER_VAR: &str = "INVOICE_TRAIL_LEDGER_ID";
const NO_LEDGER: &str =
    "INVOICE_TRAIL_LEDGER_ID is not set; run `business create` first and store the printed id";

/// Exit code 1 (the command failed) or 2 (usage or configuration).
struct Fail(u8, String);

fn cmd_err(e: impl std::fmt::Display) -> Fail {
    Fail(1, e.to_string())
}

fn usage_err(e: impl std::fmt::Display) -> Fail {
    Fail(2, e.to_string())
}

/// Settings after the config check, before any adapter exists.
struct Settings {
    api_url: String,
    token: Option<Token>,
    ledger_id: Option<String>,
}

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// Check the environment. `export` may go on without a token (design gap 1).
fn settings(command: &Command) -> Result<Settings, Fail> {
    let lookup = |name: &str| env_var(name);
    match Config::from_env(&lookup) {
        Ok(c) => Ok(Settings {
            api_url: c.api_url,
            token: Some(Token::new(c.token.expose())),
            ledger_id: c.ledger_id,
        }),
        Err(e) if matches!(command, Command::Export { .. }) && e.missing == [TOKEN_VAR] => {
            Ok(Settings {
                api_url: env_var(URL_VAR).unwrap_or_default(),
                token: None,
                ledger_id: env_var(LEDGER_VAR),
            })
        }
        Err(e) => Err(usage_err(e)),
    }
}

fn parse_fy(text: &str) -> Result<FinancialYear, Fail> {
    let year: u16 = text
        .parse()
        .map_err(|_| usage_err("--fy must be a year such as 2025"))?;
    financial_year_from_start(year).map_err(|e| usage_err(format!("--fy: {e}")))
}

fn target(gstin: &str, fy: &str, number: &str) -> Result<InvoiceId, Fail> {
    let gstin = Gstin::parse(gstin).map_err(|e| usage_err(format!("--gstin: {e}")))?;
    let number = InvoiceNumber::parse(number).map_err(|e| usage_err(format!("number: {e}")))?;
    Ok(InvoiceId(invoice_id(&gstin, parse_fy(fy)?, &number)))
}

fn bundle_path(number: &str, out: Option<&str>) -> PathBuf {
    match out {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(format!("{}.bundle.json", number.replace('/', "_"))),
    }
}

async fn run(command: Command, s: Settings) -> Result<String, Fail> {
    if let Command::BusinessCreate { gstin } = &command {
        let gstin = Gstin::parse(gstin).map_err(|e| usage_err(format!("--gstin: {e}")))?;
        let port = HttpPort::new(&s.api_url, s.token, None);
        let id = create_business(&port, &gstin).await.map_err(cmd_err)?;
        return Ok(format!("{LEDGER_VAR}={id}"));
    }
    let ledger = s.ledger_id.clone().ok_or_else(|| usage_err(NO_LEDGER))?;
    let can_issue_digest = s.token.is_some();
    let port = HttpPort::new(&s.api_url, s.token, Some(&ledger));
    match command {
        Command::BusinessCreate { .. } => unreachable!("handled above"),
        Command::Seed => {
            seed(&port, Some(&ledger)).await.map_err(cmd_err)?;
            Ok("the demo business is seeded (a rerun writes nothing)".into())
        }
        Command::Issue { file } => {
            let input = read_invoice_file(Path::new(&file)).map_err(cmd_err)?;
            let id = issue_invoice(&port, input).await.map_err(cmd_err)?;
            Ok(format!("issued {}", id.0))
        }
        Command::Edit {
            number,
            file,
            reason,
            editor,
        } => {
            let input = read_invoice_file(Path::new(&file)).map_err(cmd_err)?;
            let (gstin, fy) = (
                input.seller_gstin.as_str().to_owned(),
                input.date.financial_year(),
            );
            let id = target(&gstin, &fy.to_string(), &number)?;
            let id = edit_invoice(&port, &id, input, &reason, &editor)
                .await
                .map_err(cmd_err)?;
            Ok(format!("edited {}", id.0))
        }
        Command::Cancel {
            number,
            gstin,
            fy,
            reason,
            editor,
        } => {
            let id = target(&gstin, &fy, &number)?;
            let id = cancel_invoice(&port, &id, &reason, &editor)
                .await
                .map_err(cmd_err)?;
            Ok(format!("cancelled {}", id.0))
        }
        Command::CreditNote { of_number, file } => {
            let note = read_credit_note_file(Path::new(&file)).map_err(cmd_err)?;
            let of =
                InvoiceNumber::parse(&of_number).map_err(|e| usage_err(format!("number: {e}")))?;
            let original = InvoiceId(invoice_id(&note.seller_gstin, note.original_fy, &of));
            let id = issue_credit_note(&port, &original, note.number, note.date)
                .await
                .map_err(cmd_err)?;
            Ok(format!("issued credit note {}", id.0))
        }
        Command::Export {
            number,
            gstin,
            fy,
            out,
        } => {
            let id = target(&gstin, &fy, &number)?;
            if can_issue_digest {
                let newest = newest_seq(&port, &id).await.map_err(cmd_err)?;
                issue_covering_digest(&port, newest)
                    .await
                    .map_err(cmd_err)?;
            }
            let bundle = export_invoice(&port, &id).await.map_err(cmd_err)?;
            let text = serde_json::to_string_pretty(&bundle).map_err(cmd_err)?;
            let path = bundle_path(&number, out.as_deref());
            std::fs::write(&path, text)
                .map_err(|_| cmd_err("the bundle file could not be written"))?;
            Ok(format!("wrote {}", path.display()))
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match cli::parse(&args) {
        Err(why) => Err(usage_err(format!("{why}\n\n{}", cli::HELP))),
        Ok(Parsed::Help) => {
            print!("{}", cli::HELP);
            return ExitCode::SUCCESS;
        }
        Ok(Parsed::Run(command)) => match settings(&command) {
            Ok(s) => run(command, s).await,
            Err(f) => Err(f),
        },
    };
    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(Fail(code, message)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}
