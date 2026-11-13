//! Command-line grammar of the `invoices` binary. Pure: no IO, no adapters.
use std::collections::HashMap;

pub const HELP: &str = "\
invoices: Invoice Trail commands

  invoices business create --gstin <GSTIN>
  invoices issue <file>
  invoices edit <number> <file> --reason <text> --editor <name>
  invoices cancel <number> --gstin <GSTIN> --fy <start-year> --reason <text> --editor <name>
  invoices credit-note <of-number> <file>
  invoices export <number> --gstin <GSTIN> --fy <start-year> [--out <path>]
  invoices seed

An invoice is found by its number, the seller GSTIN and the financial year.
edit and credit-note take the GSTIN and year from the file; cancel and export
take them from --gstin and --fy (--fy is the year the financial year starts,
for example 2025 for April 2025 to March 2026).
export writes <number>.bundle.json (a '/' becomes '_') in the current
directory, or the path given with --out.

Environment: KYRBEIS_API_URL, KYRBEIS_API_TOKEN, INVOICE_TRAIL_LEDGER_ID.
The token is needed only for writes; export needs it only when it must issue a digest.
Exit codes: 0 ok, 1 command failed, 2 usage or configuration error.
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    BusinessCreate {
        gstin: String,
    },
    Issue {
        file: String,
    },
    Edit {
        number: String,
        file: String,
        reason: String,
        editor: String,
    },
    Cancel {
        number: String,
        gstin: String,
        fy: String,
        reason: String,
        editor: String,
    },
    CreditNote {
        of_number: String,
        file: String,
    },
    Export {
        number: String,
        gstin: String,
        fy: String,
        out: Option<String>,
    },
    Seed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    Help,
    Run(Command),
}

struct Args {
    positional: Vec<String>,
    flags: HashMap<String, String>,
}

fn split(args: &[String]) -> Result<Option<Args>, String> {
    let mut positional = Vec::new();
    let mut flags = HashMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--help" || a == "-h" {
            return Ok(None);
        }
        if let Some(name) = a.strip_prefix("--") {
            let value = it.next().ok_or(format!("--{name} needs a value"))?;
            if flags.insert(name.to_owned(), value.clone()).is_some() {
                return Err(format!("--{name} given twice"));
            }
        } else {
            positional.push(a.clone());
        }
    }
    Ok(Some(Args { positional, flags }))
}

impl Args {
    fn need(&mut self, name: &str) -> Result<String, String> {
        self.flags
            .remove(name)
            .ok_or(format!("--{name} is required"))
    }

    fn want(&mut self, name: &str) -> Option<String> {
        self.flags.remove(name)
    }

    fn done(self, positional: usize) -> Result<Vec<String>, String> {
        if let Some(extra) = self.flags.keys().min() {
            return Err(format!("unknown option --{extra}"));
        }
        if self.positional.len() != positional {
            return Err(format!("expected {positional} argument(s)"));
        }
        Ok(self.positional)
    }
}

/// Parse the arguments after the program name.
pub fn parse(args: &[String]) -> Result<Parsed, String> {
    let Some(mut a) = split(args)? else {
        return Ok(Parsed::Help);
    };
    let name = a.positional.first().cloned().ok_or("no command given")?;
    a.positional.remove(0);
    let cmd = match name.as_str() {
        "business" => {
            if a.positional.first().map(String::as_str) != Some("create") {
                return Err("usage: business create --gstin <GSTIN>".into());
            }
            a.positional.remove(0);
            let gstin = a.need("gstin")?;
            a.done(0)?;
            Command::BusinessCreate { gstin }
        }
        "issue" => Command::Issue {
            file: a.done(1)?.remove(0),
        },
        "edit" => {
            let (reason, editor) = (a.need("reason")?, a.need("editor")?);
            let mut p = a.done(2)?;
            let file = p.remove(1);
            Command::Edit {
                number: p.remove(0),
                file,
                reason,
                editor,
            }
        }
        "cancel" => {
            let (gstin, fy) = (a.need("gstin")?, a.need("fy")?);
            let (reason, editor) = (a.need("reason")?, a.need("editor")?);
            Command::Cancel {
                number: a.done(1)?.remove(0),
                gstin,
                fy,
                reason,
                editor,
            }
        }
        "credit-note" => {
            let mut p = a.done(2)?;
            let file = p.remove(1);
            Command::CreditNote {
                of_number: p.remove(0),
                file,
            }
        }
        "export" => {
            let (gstin, fy, out) = (a.need("gstin")?, a.need("fy")?, a.want("out"));
            Command::Export {
                number: a.done(1)?.remove(0),
                gstin,
                fy,
                out,
            }
        }
        "seed" => {
            a.done(0)?;
            Command::Seed
        }
        other => return Err(format!("unknown command {other}")),
    };
    Ok(Parsed::Run(cmd))
}
