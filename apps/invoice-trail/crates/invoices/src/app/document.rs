//! Invoice and index <-> ledger document body. Paisa are decimal strings; counts and rates
//! are JSON integers. `adapters::document` re-exports the writers.
use crate::domain::error::DomainError;
use crate::domain::fy::InvoiceDate;
use crate::domain::gstin::{Gstin, StateCode};
use crate::domain::index::{Index, IndexEntry, MAX_ENTRIES};
use crate::domain::invoice::{Invoice, Kind, Line, Status, Totals};
use crate::domain::money::{Bps, Paisa};
use crate::domain::number::InvoiceNumber;
use serde_json::{Map, Value, json};

/// Why a document body could not be read back into an invoice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocError {
    /// A field is missing or has the wrong JSON type or value.
    Field(&'static str),
    /// A field holds a value the domain rejects.
    Domain(DomainError),
}

impl From<DomainError> for DocError {
    fn from(e: DomainError) -> Self {
        Self::Domain(e)
    }
}

fn amount(p: Paisa) -> Value {
    Value::String(p.0.to_string())
}

fn line_value(l: &Line) -> Value {
    json!({
        "description": l.description, "hsn": l.hsn, "quantity": l.quantity,
        "rate": amount(l.rate), "gst_bps": l.gst_bps.0,
        "taxable": amount(l.taxable), "cgst": amount(l.cgst),
        "sgst": amount(l.sgst), "igst": amount(l.igst),
    })
}

/// The `data` body of an invoice revision.
pub fn to_value(inv: &Invoice) -> Value {
    let kind = match inv.kind {
        Kind::Invoice => "invoice",
        Kind::CreditNote => "credit_note",
    };
    let status = match inv.status {
        Status::Issued => "issued",
        Status::Cancelled => "cancelled",
    };
    let t = &inv.totals;
    json!({
        "kind": kind,
        "number": inv.number.as_str(),
        "financial_year": inv.date.financial_year().start_year(),
        "date": inv.date.as_str(),
        "status": status,
        "seller": {"gstin": inv.seller_gstin.as_str(), "name": inv.seller_name},
        "buyer": {"gstin": inv.buyer_gstin.as_ref().map(Gstin::as_str), "name": inv.buyer_name},
        "place_of_supply": inv.place_of_supply.as_str(),
        "lines": inv.lines.iter().map(line_value).collect::<Vec<_>>(),
        "totals": {
            "taxable": amount(t.taxable), "cgst": amount(t.cgst), "sgst": amount(t.sgst),
            "igst": amount(t.igst), "total": amount(t.total),
        },
        "credit_note_of": inv.credit_note_of.as_ref().map(InvoiceNumber::as_str),
    })
}

fn obj<'a>(v: &'a Value, name: &'static str) -> Result<&'a Map<String, Value>, DocError> {
    v.as_object().ok_or(DocError::Field(name))
}

fn get<'a>(m: &'a Map<String, Value>, name: &'static str) -> Result<&'a Value, DocError> {
    m.get(name).ok_or(DocError::Field(name))
}

fn text<'a>(m: &'a Map<String, Value>, name: &'static str) -> Result<&'a str, DocError> {
    get(m, name)?.as_str().ok_or(DocError::Field(name))
}

fn opt_text<'a>(
    m: &'a Map<String, Value>,
    name: &'static str,
) -> Result<Option<&'a str>, DocError> {
    match get(m, name)? {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s)),
        _ => Err(DocError::Field(name)),
    }
}

fn uint(m: &Map<String, Value>, name: &'static str) -> Result<u32, DocError> {
    let n = get(m, name)?.as_u64().ok_or(DocError::Field(name))?;
    u32::try_from(n).map_err(|_| DocError::Field(name))
}

fn paisa(m: &Map<String, Value>, name: &'static str) -> Result<Paisa, DocError> {
    let s = text(m, name)?;
    let n: i64 = s.parse().map_err(|_| DocError::Field(name))?;
    if n.unsigned_abs() >= 1 << 53 || n.to_string() != s {
        return Err(DocError::Field(name));
    }
    Ok(Paisa(n))
}

fn line_from(v: &Value) -> Result<Line, DocError> {
    let m = obj(v, "lines")?;
    Ok(Line {
        description: text(m, "description")?.to_owned(),
        hsn: text(m, "hsn")?.to_owned(),
        quantity: uint(m, "quantity")?,
        rate: paisa(m, "rate")?,
        gst_bps: Bps(uint(m, "gst_bps")?),
        taxable: paisa(m, "taxable")?,
        cgst: paisa(m, "cgst")?,
        sgst: paisa(m, "sgst")?,
        igst: paisa(m, "igst")?,
    })
}

fn totals_from(m: &Map<String, Value>) -> Result<Totals, DocError> {
    Ok(Totals {
        taxable: paisa(m, "taxable")?,
        cgst: paisa(m, "cgst")?,
        sgst: paisa(m, "sgst")?,
        igst: paisa(m, "igst")?,
        total: paisa(m, "total")?,
    })
}

/// Read a document body back into an invoice. Stored amounts are taken as written, not recomputed.
pub fn from_value(v: &Value) -> Result<Invoice, DocError> {
    let m = obj(v, "document")?;
    let kind = match text(m, "kind")? {
        "invoice" => Kind::Invoice,
        "credit_note" => Kind::CreditNote,
        _ => return Err(DocError::Field("kind")),
    };
    let status = match text(m, "status")? {
        "issued" => Status::Issued,
        "cancelled" => Status::Cancelled,
        _ => return Err(DocError::Field("status")),
    };
    let seller = obj(get(m, "seller")?, "seller")?;
    let buyer = obj(get(m, "buyer")?, "buyer")?;
    let totals = obj(get(m, "totals")?, "totals")?;
    let lines = get(m, "lines")?
        .as_array()
        .ok_or(DocError::Field("lines"))?;
    let date = InvoiceDate::parse(text(m, "date")?)?;
    let fy = get(m, "financial_year")?.as_u64();
    if fy != Some(u64::from(date.financial_year().start_year())) {
        return Err(DocError::Field("financial_year"));
    }
    Ok(Invoice {
        kind,
        number: InvoiceNumber::parse(text(m, "number")?)?,
        date,
        seller_gstin: Gstin::parse(text(seller, "gstin")?)?,
        seller_name: text(seller, "name")?.to_owned(),
        buyer_gstin: Gstin::parse_optional(opt_text(buyer, "gstin")?)?,
        buyer_name: text(buyer, "name")?.to_owned(),
        place_of_supply: StateCode::parse(text(m, "place_of_supply")?)?,
        lines: lines.iter().map(line_from).collect::<Result<_, _>>()?,
        totals: totals_from(totals)?,
        status,
        credit_note_of: opt_text(m, "credit_note_of")?
            .map(InvoiceNumber::parse)
            .transpose()?,
    })
}

/// The `data` body of a financial-year index: money as paisa strings.
pub fn index_document(index: &Index) -> Value {
    let entries: Vec<Value> = index
        .entries()
        .iter()
        .map(|e| {
            json!({
                "invoice_id": e.invoice_id, "number": e.number, "date": e.date,
                "buyer": e.buyer, "total": e.total.0.to_string(),
                "status": e.status, "kind": e.kind,
            })
        })
        .collect();
    json!({ "kind": "index", "financial_year": index.financial_year, "entries": entries })
}

/// Read an index document body back.
pub fn index_from_value(value: &Value) -> Result<Index, DomainError> {
    let bad = || DomainError::BadIndex;
    let obj = value.as_object().ok_or_else(bad)?;
    if obj.get("kind").and_then(Value::as_str) != Some("index") {
        return Err(bad());
    }
    let year = obj
        .get("financial_year")
        .and_then(Value::as_u64)
        .ok_or_else(bad)?;
    let year = u16::try_from(year).map_err(|_| bad())?;
    let list = obj
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(bad)?;
    if list.len() > MAX_ENTRIES {
        return Err(DomainError::IndexFull);
    }
    let entries = list.iter().map(entry_from).collect::<Result<_, _>>()?;
    Ok(Index::from_parts(year, entries))
}

fn entry_from(value: &Value) -> Result<IndexEntry, DomainError> {
    let obj = value.as_object().ok_or(DomainError::BadIndex)?;
    let text = |key: &str| {
        obj.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(DomainError::BadIndex)
    };
    let total = text("total")?
        .parse::<i64>()
        .map_err(|_| DomainError::BadIndex)?;
    Ok(IndexEntry {
        invoice_id: text("invoice_id")?,
        number: text("number")?,
        date: text("date")?,
        buyer: text("buyer")?,
        total: Paisa(total),
        status: text("status")?,
        kind: text("kind")?,
    })
}
