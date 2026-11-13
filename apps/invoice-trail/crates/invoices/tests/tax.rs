//! Tax split and totals (requirements I1.1 to I1.3, I2.1 to I2.5).
//!
//! API these tests fix for task 4.2 (design: "Money", "Document shapes"):
//!
//! ```text
//! domain::tax::div_round_half_up(num: i128, den: i128) -> i128
//!     The only rounding function. Rounds half up (ties toward +infinity) for den > 0.
//!     Called per line and per tax head.
//! domain::invoice::Kind            enum { Invoice, CreditNote }
//! domain::invoice::Status          enum { Issued, Cancelled }   (Debug, Clone, Copy, PartialEq, Eq)
//! domain::invoice::LineInput       plain struct, all fields pub:
//!     description: String, hsn: String, quantity: u32, rate: Paisa, gst_bps: Bps
//! domain::invoice::InvoiceInput    plain struct, all fields pub:
//!     kind: Kind, number: InvoiceNumber, date: InvoiceDate,
//!     seller_gstin: Gstin, seller_name: String,
//!     buyer_gstin: Option<Gstin>, buyer_name: String,
//!     place_of_supply: StateCode, lines: Vec<LineInput>,
//!     credit_note_of: Option<InvoiceNumber>
//! domain::invoice::build(InvoiceInput) -> Result<Invoice, DomainError>
//!     seller state = seller_gstin.state_code(); equal to place_of_supply is intra-state.
//!     Per line (i128 math):
//!       taxable = quantity * rate
//!       inter:  igst = round(taxable * bps / 10000), cgst = sgst = 0
//!       intra:  cgst = sgst = round(taxable * bps / 20000), igst = 0
//!     Any amount of 2^53 paisa or more in absolute value gives
//!     DomainError::AmountOutOfRange. The result has status Status::Issued.
//! domain::invoice::Invoice         pub fields: lines: Vec<Line>, totals: Totals, status: Status
//! domain::invoice::Line            pub fields (all Paisa): taxable, cgst, sgst, igst
//! domain::invoice::Totals          pub fields (all Paisa): taxable, cgst, sgst, igst, total
//!     Each total field is the exact sum of the matching line field;
//!     total = taxable + cgst + sgst + igst.
//! ```
//!
//! Existing types used: `Paisa(pub i64)`, `Bps(pub u32)`, `Gstin`, `StateCode`,
//! `InvoiceDate`, `InvoiceNumber`. Oracles below use i128 integer math only.
//! GSTIN fixtures are fake (PAN part `AAAAA0000A`). Counterexample seeds are kept in
//! `tests/regressions/tax.txt`.
use invoices::domain::fy::InvoiceDate;
use invoices::domain::gstin::{Gstin, StateCode};
use invoices::domain::invoice::{Invoice, InvoiceInput, Kind, LineInput, Status, build};
use invoices::domain::money::{Bps, Paisa};
use invoices::domain::number::InvoiceNumber;
use invoices::domain::tax::div_round_half_up;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/tax.txt",
        ))),
        ..ProptestConfig::with_cases(256)
    }
}

fn state(code: u8) -> StateCode {
    StateCode::parse(&format!("{code:02}")).expect("valid state code")
}

fn gstin_in(code: u8) -> Gstin {
    Gstin::parse(&format!("{code:02}AAAAA0000A1Z5")).expect("fake gstin")
}

fn line(quantity: u32, rate: i64, bps: u32) -> LineInput {
    LineInput {
        description: "Widget".to_owned(),
        hsn: "9983".to_owned(),
        quantity,
        rate: Paisa(rate),
        gst_bps: Bps(bps),
    }
}

fn input(seller_code: u8, supply_code: u8, lines: Vec<LineInput>) -> InvoiceInput {
    InvoiceInput {
        kind: Kind::Invoice,
        number: InvoiceNumber::parse("INV/001").expect("number"),
        date: InvoiceDate::parse("2025-06-15").expect("date"),
        seller_gstin: gstin_in(seller_code),
        seller_name: "Seller".to_owned(),
        buyer_gstin: None,
        buyer_name: "Buyer".to_owned(),
        place_of_supply: state(supply_code),
        lines,
        credit_note_of: None,
    }
}

fn built(seller: u8, supply: u8, lines: Vec<LineInput>) -> Invoice {
    build(input(seller, supply, lines)).expect("build")
}

/// Oracle: round half up for a positive denominator, integers only.
fn oracle_round(num: i128, den: i128) -> i128 {
    (2 * num + den).div_euclid(2 * den)
}

fn p(v: i128) -> Paisa {
    Paisa(i64::try_from(v).expect("fits i64"))
}

#[test]
fn intra_state_uses_cgst_sgst() {
    // 3 x 1000.00 at 18%: taxable 300000 paisa, each half 27000, no IGST.
    let inv = built(27, 27, vec![line(3, 100_000, 1800)]);
    let l = &inv.lines[0];
    assert_eq!(l.taxable, Paisa(300_000));
    assert_eq!(l.cgst, Paisa(27_000));
    assert_eq!(l.sgst, Paisa(27_000));
    assert_eq!(l.igst, Paisa(0));
    assert_eq!(inv.totals.total, Paisa(354_000));
    assert_eq!(inv.status, Status::Issued);
    // An odd rate loses nothing before rounding: 5% / 2 is 250 bps of 100000.
    let odd = built(27, 27, vec![line(1, 100_000, 5)]);
    assert_eq!(odd.lines[0].cgst, Paisa(25)); // 100000 * 5 / 20000 = 25 exactly
}

#[test]
fn inter_state_uses_igst() {
    let inv = built(27, 29, vec![line(3, 100_000, 1800)]);
    let l = &inv.lines[0];
    assert_eq!(l.taxable, Paisa(300_000));
    assert_eq!(l.igst, Paisa(54_000));
    assert_eq!(l.cgst, Paisa(0));
    assert_eq!(l.sgst, Paisa(0));
    assert_eq!(inv.totals.igst, Paisa(54_000));
    assert_eq!(inv.totals.total, Paisa(354_000));
}

#[test]
fn totals_exact_to_the_paisa() {
    // Inter-state: taxable 150, 1% is 1.5 paisa, rounds half up to 2.
    let inter = built(27, 29, vec![line(3, 50, 100)]);
    assert_eq!(inter.lines[0].igst, Paisa(2));
    assert_eq!(inter.totals.total, Paisa(152));
    // Intra-state: taxable 100, half of 1% is exactly 0.5 paisa per head, each rounds to 1.
    // Rounding the two heads together would give 1, so rounding is per head.
    let intra = built(27, 27, vec![line(1, 100, 100)]);
    assert_eq!(intra.lines[0].cgst, Paisa(1));
    assert_eq!(intra.lines[0].sgst, Paisa(1));
    assert_eq!(intra.totals.total, Paisa(102));
    // Two half-paisa lines add up line by line, not on the summed taxable value.
    let two = built(27, 29, vec![line(1, 50, 100), line(1, 50, 100)]);
    assert_eq!(two.totals.igst, Paisa(2));
    assert_eq!(two.totals.total, Paisa(102));
    // The single rounding function itself.
    assert_eq!(div_round_half_up(1, 2), 1);
    assert_eq!(div_round_half_up(3, 2), 2);
    assert_eq!(div_round_half_up(1, 3), 0);
    assert_eq!(div_round_half_up(0, 7), 0);
}

fn line_strategy() -> impl Strategy<Value = LineInput> {
    (1u32..=1000, 0i64..=1_000_000_000, 0u32..=2800).prop_map(|(q, r, b)| line(q, r, b))
}

proptest! {
    #![proptest_config(config())]

    // proves I1
    #[test]
    fn tax_heads_follow_place_of_supply(
        seller in 1u8..=38,
        supply in 1u8..=38,
        l in line_strategy(),
    ) {
        let taxable = i128::from(l.quantity) * i128::from(l.rate.0);
        let bps = i128::from(l.gst_bps.0);
        let inv = built(seller, supply, vec![l]);
        let out = &inv.lines[0];
        if seller == supply {
            let half = oracle_round(taxable * bps, 20_000);
            prop_assert_eq!(out.igst, Paisa(0));
            prop_assert_eq!(out.cgst, out.sgst);
            prop_assert_eq!(out.cgst, p(half));
        } else {
            prop_assert_eq!(out.cgst, Paisa(0));
            prop_assert_eq!(out.sgst, Paisa(0));
            prop_assert_eq!(out.igst, p(oracle_round(taxable * bps, 10_000)));
        }
    }

    // proves I2
    #[test]
    fn totals_are_exact(
        seller in 1u8..=38,
        supply in 1u8..=38,
        lines in proptest::collection::vec(line_strategy(), 1..=6),
    ) {
        let intra = seller == supply;
        let mut taxable = 0i128;
        let mut cgst = 0i128;
        let mut sgst = 0i128;
        let mut igst = 0i128;
        for l in &lines {
            let t = i128::from(l.quantity) * i128::from(l.rate.0);
            let n = t * i128::from(l.gst_bps.0);
            taxable += t;
            if intra {
                let half = oracle_round(n, 20_000);
                cgst += half;
                sgst += half;
            } else {
                igst += oracle_round(n, 10_000);
            }
        }
        let inv = built(seller, supply, lines.clone());
        for (out, l) in inv.lines.iter().zip(&lines) {
            prop_assert_eq!(
                i128::from(out.taxable.0),
                i128::from(l.quantity) * i128::from(l.rate.0)
            );
        }
        let t = &inv.totals;
        let sum = |f: fn(&invoices::domain::invoice::Line) -> Paisa| -> i128 {
            inv.lines.iter().map(|x| i128::from(f(x).0)).sum()
        };
        prop_assert_eq!(sum(|x| x.taxable), i128::from(t.taxable.0));
        prop_assert_eq!(sum(|x| x.cgst), i128::from(t.cgst.0));
        prop_assert_eq!(sum(|x| x.sgst), i128::from(t.sgst.0));
        prop_assert_eq!(sum(|x| x.igst), i128::from(t.igst.0));
        prop_assert_eq!(i128::from(t.taxable.0), taxable);
        prop_assert_eq!(i128::from(t.cgst.0), cgst);
        prop_assert_eq!(i128::from(t.sgst.0), sgst);
        prop_assert_eq!(i128::from(t.igst.0), igst);
        prop_assert_eq!(
            i128::from(t.total.0),
            taxable + cgst + sgst + igst
        );
    }
}
