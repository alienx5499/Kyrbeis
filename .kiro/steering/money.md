---
inclusion: fileMatch
fileMatchPattern: "apps/invoice-trail/**"
---
# Money and GST rules

- Money is integer paisa, written as a decimal string in JSON; never a float type anywhere (`#![deny(clippy::float_arithmetic)]`).
- Tax rates are integer basis points.
- Intra-state supply: CGST + SGST. Inter-state supply: IGST. Totals must equal lines plus tax to the paisa.
- Every edit and every cancellation needs a non-empty reason. Invoice numbers are unique per GSTIN and financial year and never change. Invoices are cancelled, never deleted; corrections are credit notes.
- Do not cite legal rule numbers in user-facing text until their primary text is saved in `docs/`.
