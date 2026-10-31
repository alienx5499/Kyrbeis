---
inclusion: always
---
# Vocabulary

Use exactly these terms in code, specs, tests and docs.

- **Ledger**: one named, append-only record of everything that happened to a set of documents. One ledger per business, plus one for agent actions.
- **Journal**: the ordered sequence of all revisions in a ledger; the source of truth.
- **Table**: a named group of documents inside a ledger.
- **Document**: one thing tracked over time, with a stable id across its versions.
- **Revision**: one version of a document, written once and never changed. Every change, including deletion, adds a revision.
- **Current revision** / **superseded revision**: the newest revision of a document / any older one. Code says "superseded revision", never "ghost"; "ghost" is console and film copy only.
- **Block**: the revisions committed together, all or nothing. **Height**: a block's position, from zero.
- **Digest**: a fingerprint of every revision up to a tip (`tip_seq`, `tree_size`, `root`). **Tip**: the newest point a digest covers.
- **Proof**: an inclusion proof (a revision is in the journal) or a consistency proof (a later journal still contains an earlier one).
- **Anchor**: a public Bitcoin timestamp of a digest, pending until confirmed. **Anchor height**: the Bitcoin block height of confirmation, never the same thing as a ledger height.
- **Verification**: recomputing digests from stored revisions and comparing them with stored digests, anchors and the public mirror. **Tamper finding**: a result naming exactly where history no longer matches. **Clean**: no findings.
- **Public mirror**: digests and anchor receipts kept outside the database, so deleting records inside it is detectable.
- **Protection window**: the time between writing a revision and the confirmation of the first anchor that covers it.
- **Agent session** / **agent action**: one run of an AI agent / one tool call in it, stored as tool name, repo-relative path and hashes, never raw content.
- **Business**, **invoice**, **invoice edit**, **cancellation**, **credit note**, **reviewer** (the CA), **proof bundle** (an invoice, its history and proofs for offline checking). Invoices are cancelled, never deleted.
