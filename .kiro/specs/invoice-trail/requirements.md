# Requirements Document

## Introduction

Invoice Trail is the second app built on the Kyrbeis skeleton. It keeps the invoices of an Indian GST business in a Kyrbeis ledger, so every issue, edit and cancellation is a revision with who made it and why. A chartered accountant (CA) can check the full history of any invoice, even offline, from one exported file. Kyrbeis detects tampering; it does not prevent it. History is protected only once an anchor is confirmed, and a rewrite is then detectable without the operator's help.

Invoice Trail reaches the ledger only through the public Kyrbeis HTTP API and uses no skeleton crate.

## Glossary

- **Invoices_Crate**: the Rust crate `apps/invoice-trail/crates/invoices` (library plus binary `invoices`).
- **Web_App**: the Next.js 16 app `apps/invoice-trail/web`.
- **Verifier**: the single file `apps/invoice-trail/verifier/verify.html`.
- **Port**: the trait through which the application layer reads and writes the ledger.
- **Ledger_Adapter**: the HTTP adapter implementing the Port. It is the only code that knows the Kyrbeis API JSON shapes.
- **Api_Url**, **Api_Token**, **Ledger_Id**: the values of `KYRBEIS_API_URL`, `KYRBEIS_API_TOKEN` and `INVOICE_TRAIL_LEDGER_ID`.
- **Paisa**: one hundredth of a rupee. An amount is an `i64` count of paisa, written in JSON as a decimal string.
- **Basis_Points**: a tax rate as an integer, 100 basis points being 1 percent.
- **GSTIN**: the 15-character GST identification number. **State_Code**: its first two digits.
- **Financial_Year**: April to March, named by its starting year.
- **Invoice_Id**: the lowercase hyphenated UUID formed from the first 16 bytes of the SHA-256 of `gstin|financial_year|number`. The Kyrbeis API accepts only UUID document ids.
- **Index_Document**: the document in the table `index` for one Financial_Year, holding one summary (number, date, buyer, total, status) per invoice.
- **Bundle**: the JSON file written by `invoices export`.

## Requirements

### Requirement I1: Tax split follows the place of supply

**User Story:** As a business owner, I want the right tax heads, so that the invoice is valid.

#### Acceptance Criteria

1. WHEN an invoice is built or edited and the seller's State_Code equals the place of supply, THE Invoices_Crate SHALL compute CGST and SGST, each at half the rate.
2. WHEN an invoice is built or edited and the seller's State_Code differs from the place of supply, THE Invoices_Crate SHALL compute IGST at the full rate.
3. Proved by: `intra_state_uses_cgst_sgst`, `inter_state_uses_igst`.

### Requirement I2: Totals are exact to the paisa

**User Story:** As a CA, I want totals that add up exactly, so that I can trust them.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL compute each line's taxable value as quantity times rate.
2. THE Invoices_Crate SHALL compute the invoice total as the sum of all taxable values plus all tax.
3. THE Invoices_Crate SHALL round in one function only, rounding half up to the paisa, per line and per tax head.
4. FOR ALL generated lines and rates, the total SHALL equal the sum of its parts exactly (256 cases, `// proves I2`).
5. Proved by: `totals_exact_to_the_paisa`, using a line whose tax rounds at half a paisa.

### Requirement I3: Edits and cancellations carry a reason and an editor

**User Story:** As a CA, I want to know who changed an invoice and why.

#### Acceptance Criteria

1. IF an edit or cancellation has an empty reason after trimming, or no editor, THEN THE Invoices_Crate SHALL reject the command with a named error and write nothing.
2. WHEN an edit or cancellation is accepted, THE Invoices_Crate SHALL store the reason and the editor in the revision metadata.
3. Proved by: `edit_without_reason_rejected`, `cancel_without_reason_rejected`, each also checking that nothing was written.

### Requirement I4: Invoice numbers are fixed and unique

**User Story:** As a business owner, I want each number used once, so that the sequence is trustworthy.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL keep an invoice's number unchanged after issue.
2. THE Invoices_Crate SHALL accept a number once per GSTIN and Financial_Year.
3. IF an invoice is issued with a number already used under the same GSTIN and Financial_Year, THEN THE Invoices_Crate SHALL reject it before writing anything.
4. WHEN the same number is issued in the next Financial_Year, THE Invoices_Crate SHALL accept it.
5. Proved by: `invoice_number_immutable`, `duplicate_number_same_fy_rejected`.

### Requirement I5: Cancel, never delete

**User Story:** As a CA, I want cancelled invoices to stay visible and corrections to be explicit.

#### Acceptance Criteria

1. IF an edit or cancellation targets a cancelled invoice, THEN THE Invoices_Crate SHALL reject it with a named error and write nothing.
2. WHEN a credit note is issued, THE Invoices_Crate SHALL write a new invoice document whose lines carry negative amounts and which names the original's number.
3. THE Invoices_Crate SHALL offer no delete command and SHALL never send a delete operation to the ledger.
4. Proved by: `cancelled_invoice_not_editable`, `credit_note_negative_paisa_exact`.

### Requirement I6: Money is integer paisa

**User Story:** As a maintainer, I want no rounding surprises from floating-point numbers.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL hold amounts as `i64` paisa and rates as `u32` Basis_Points.
2. THE Invoices_Crate SHALL parse an amount only from a decimal string with at most two decimal places.
3. IF an amount has three or more decimal places, THEN THE Invoices_Crate SHALL reject it with a named error.
4. IF an amount is at or above 2^53 paisa, THEN THE Invoices_Crate SHALL reject it with a named error.
5. THE Invoices_Crate SHALL send amounts across the API as decimal strings.
6. THE Invoices_Crate SHALL deny `clippy::float_arithmetic`, and neither the Invoices_Crate nor the money code of the Verifier SHALL use a floating-point type or operation.
7. FOR ALL valid paisa strings, parsing then printing SHALL give the identical string (256 cases, `// proves I6`).
8. Proved by: `amount_above_2_pow_53_rejected`, `three_decimal_places_rejected`, `no_float_in_source` (greps the source for `f32` and `f64`).

### Requirement I7: GSTIN format

**User Story:** As a business owner, I want bad tax ids caught before they are recorded.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL accept a GSTIN only as 15 characters in the standard format, and SHALL take the State_Code from its first two digits.
2. IF a GSTIN or State_Code is malformed, THEN THE Invoices_Crate SHALL reject it with a named error.
3. THE Invoices_Crate SHALL treat the buyer's GSTIN as optional, for a sale to a consumer.
4. Proved by: `malformed_gstin_rejected`. Fixtures use obviously fake GSTINs.

### Requirement I8: Ledger layout and versions

**User Story:** As a reviewer, I want one clear layout readable through the public API.

#### Acceptance Criteria

1. WHEN `invoices business create` runs, THE Invoices_Crate SHALL create one ledger named from the business GSTIN with the tables `invoices` and `index`, print the Ledger_Id, and treat an existing table as created.
2. THE Invoices_Crate SHALL store each invoice as one document, and SHALL write every issue, edit, cancellation and credit note as a new revision through the commit-block route.
3. WHEN a command writes a new revision, THE Invoices_Crate SHALL first read the document's stored version and send it as the expected version, and SHALL NOT assume a version number (versions start at 0).
4. IF the expected version is stale, THEN THE Invoices_Crate SHALL return a named error and write nothing.
5. Proved by: `edit_reads_stored_version`, `stale_version_rejected`, against an in-memory fake of the Port.

### Requirement I9: Listing without one request per invoice

**User Story:** As a business owner, I want the invoice list to load fast.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL keep one Index_Document per Financial_Year in the table `index`, because the API has no route that lists a table's documents.
2. WHEN an invoice changes, THE Invoices_Crate SHALL commit the invoice revision and the new Index_Document revision in one block (the commit-block route accepts several writes, each to a different document).
3. WHEN the list page loads, THE Web_App SHALL make one request for the Index_Document.
4. WHEN an invoice page loads, THE Web_App SHALL make a fixed number of requests that does not depend on the number of revisions or lines.
5. Proved by: `index_updated_in_same_block_as_invoice`.

### Requirement I10: Proof bundle

**User Story:** As a CA, I want one file holding everything needed to check an invoice.

#### Acceptance Criteria

1. WHEN `invoices export <number>` runs, THE Invoices_Crate SHALL write one JSON file holding the invoice's current state, every revision with its metadata, an inclusion proof for each revision, the covering digest, and its anchor or the text "not yet anchored".
2. THE Bundle SHALL hold nothing from other invoices beyond proof hashes.
3. Proved by: `bundle_holds_every_revision_and_proof`.

### Requirement I11: Offline verifier

**User Story:** As a CA, I want to check a bundle on my own machine, so that I need not trust the operator.

#### Acceptance Criteria

1. THE Verifier SHALL be one self-contained file that makes no network request and loads no external script, with the hash code inlined from `skeleton/packages/hash` by a build script and not copied by hand.
2. WHEN the user chooses a Bundle file, THE Verifier SHALL recompute every revision's leaf hash and inclusion proof up to the digest.
3. THE Verifier SHALL show for each revision "verified" or "failed", with the reason.
4. IF an amount, reason or date is changed, or revisions are reordered, THEN THE Verifier SHALL show "failed" for the affected revisions.
5. THE Verifier SHALL show the anchor as reported, with its Bitcoin block when present.
6. Proved by: `bundle_verifies_offline` (under Node, on the same logic the HTML uses), `tampered_amount_fails`, `tampered_reason_fails`, `reordered_revisions_fail`.

### Requirement I12: Commands

**User Story:** As an operator, I want simple commands, including a demo.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL provide the binary `invoices` with these commands: `business create`, `issue <file>`, `edit <number> <file> --reason --editor`, `cancel <number> --reason --editor`, `credit-note <of-number> <file>`, `export <number>` and `seed`. Input files are JSON with amounts as strings.
2. WHEN `invoices seed` runs, THE Invoices_Crate SHALL create one demo business with a month of invoices that includes at least one edit, one cancellation and one credit note.
3. WHEN `invoices seed` runs a second time, THE Invoices_Crate SHALL write nothing new.
4. IF the Ledger_Id is unset, THEN `invoices seed` SHALL exit with a message to run `business create` first and write nothing.
5. Proved by: `seed_twice_writes_nothing_new`.

### Requirement I13: Configuration

**User Story:** As an operator, I want clear failures when settings are missing.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL read the Api_Url from `KYRBEIS_API_URL`, the Api_Token from `KYRBEIS_API_TOKEN` and the Ledger_Id from `INVOICE_TRAIL_LEDGER_ID`.
2. THE file `.env.example` SHALL list `INVOICE_TRAIL_LEDGER_ID=` with an empty value.
3. IF the Api_Url or Api_Token is unset or empty, THEN every write command SHALL exit with a non-zero code, print a message naming each missing variable, send no request and write nothing.
4. THE Invoices_Crate SHALL keep the Api_Token out of output, logs and error messages.
5. Proved by: `write_without_config_writes_nothing`.

### Requirement I14: Web views

**User Story:** As a business owner or CA, I want to browse invoices and check one.

#### Acceptance Criteria

1. THE Web_App SHALL send only GET requests, hold no Api_Token, and build its components from `@kyrbeis/console-kit`.
2. THE Web_App SHALL provide a business view listing the invoices of a Financial_Year from the Index_Document: number, date, buyer, total and status.
3. THE Web_App SHALL provide a CA view per invoice showing the current invoice, then every revision in order with editor, reason, time and the changed fields, each with ProofPath and AnchorBadge, and a button that downloads the Bundle.
4. THE Web_App SHALL show amounts in Indian format (for example ₹1,23,456.78) from paisa strings without floating-point numbers.
5. WHILE a request is pending, THE Web_App SHALL show a loading state; IF the Index_Document or invoice has no entries, THEN it SHALL show an empty state; IF a request fails, THEN it SHALL show an error state and no data.
6. THE Web_App SHALL render without horizontal scrolling from 320 px width, in the light and dark themes.
7. Proved by: component tests for both views in loading, empty, error and filled states with a fake fetch and no network, and one test formatting 12345678 paisa as ₹1,23,456.78.

### Requirement I15: Layering, limits and repo changes

**User Story:** As a maintainer, I want the app to follow the skeleton's rules.

#### Acceptance Criteria

1. THE Invoices_Crate SHALL keep the domain free of I/O and async, reach the ledger only through the Port from the application layer, keep command handlers returning only an id or an error, and keep queries free of writes.
2. THE Ledger_Adapter SHALL be the only code that knows the Kyrbeis API JSON shapes.
3. THE Invoices_Crate SHALL wire concrete types only in the `main` function of the binary.
4. THE Invoices_Crate SHALL declare no dependency on any crate under `skeleton/crates`.
5. THE Invoices_Crate, Web_App and Verifier sources SHALL keep every file at 280 lines or fewer.
6. THE Invoices_Crate and Web_App SHALL make no HTTP call in a per-item loop when one request can carry all items, read each document once per command, and sort and total once. IF a page or command needs more than a fixed number of requests, THEN the design SHALL state the number and why.
7. THE feature SHALL change nothing under `skeleton/`, `apps/agent-witness` or `.kiro/agents`.
8. THE feature SHALL edit only these shared files: the root `Cargo.toml` members, `pnpm-workspace.yaml`, `Dockerfile` and `.dockerignore` (adding the new crate folder so the image still builds), and `.env.example` (adding the I13 line).
9. THE feature SHALL contain no secret-looking value, including in test fixtures.
