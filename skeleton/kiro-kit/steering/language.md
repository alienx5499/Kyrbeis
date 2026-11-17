---
inclusion: always
---
# Vocabulary for an app built on the skeleton

Use exactly these terms in code, specs, tests and docs. Add your own app terms at the end, and never reuse one of these words for a different thing.

- **Ledger**: one named, append-only record of everything that happened to a set of documents.
- **Journal**: the ordered sequence of all revisions in a ledger; the source of truth.
- **Table**: a named group of documents inside a ledger.
- **Document**: one thing tracked over time, with a stable id across its versions.
- **Revision**: one version of a document, written once and never changed. Every change, including deletion, adds a revision.
- **Current revision** / **superseded revision**: the newest revision of a document / any older one. Code says "superseded revision", never "ghost".
- **Block**: the revisions committed together, all or nothing. **Height**: a block's position, from zero.
- **Digest**: a fingerprint of every revision up to a tip (`tip_seq`, `tree_size`, `root`). **Tip**: the newest point a digest covers.
- **Proof**: an inclusion proof (a revision is in the journal) or a consistency proof (a later journal still contains an earlier one).
- **Anchor**: a public Bitcoin timestamp of a digest, pending until confirmed. **Anchor height**: the Bitcoin block height of confirmation, never the same thing as a ledger height.
- **Verification**: recomputing digests from stored revisions and comparing them with stored digests, anchors and the public mirror. **Tamper finding**: a result naming exactly where history no longer matches. **Clean**: no findings.
- **Public mirror**: digests and anchor receipts kept outside the database, so deleting records inside it is detectable.
- **Protection window**: the time between writing a revision and the confirmation of the first anchor that covers it.

## Honest claims

- Kyrbeis detects tampering; it does not prevent it.
- Say "without being detected" and "once confirmed". Never claim prevention or absolute immutability.

## Your app terms

Add one line per term here.
