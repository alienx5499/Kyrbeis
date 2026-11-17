---
name: verify-history
description: Check a Kyrbeis ledger and read a document's history and proofs. Use when the user asks whether history was changed or wants a proof.
---

# Verify history

Verification recomputes digests from stored revisions and compares them with
stored digests, anchors and the public mirror.

1. Call `verify` with the ledger. The result is clean when there are no findings.
   Otherwise each tamper finding names exactly where history no longer matches.
2. Report the result as it is. Do not call a ledger safe from a clean result
   alone: a clean result means nothing was found, and only a confirmed anchor
   means a rewrite would be detected.
3. To read a document, call `history` (every revision, oldest first, superseded
   ones included) or `head` (the newest revision at a digest, with its proof).
4. To get a fingerprint, call `get_digest` for the newest digest or a given id.
5. To prove one revision is in the journal, call `prove` with the revision `seq`
   and a digest id. A proof can be checked offline.

Tools: `record_fact` writes and needs `KYRBEIS_API_TOKEN`. `history`, `head`,
`verify`, `get_digest` and `prove` only read.

Kyrbeis detects tampering. It does not prevent it. Once an anchor is confirmed,
history it covers cannot be rewritten without being detected.
