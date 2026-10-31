---
inclusion: always
---
# Product

Kyrbeis is an open-source skeleton for apps whose history must be provable. It brings back Amazon QLDB's ledger model (append-only journal, revisions, Merkle digests and proofs) on plain Postgres, and anchors every digest to Bitcoin through OpenTimestamps. Once a digest is confirmed on Bitcoin, nobody, not even the operator, can rewrite that history without it being detected. Kyrbeis detects tampering; it does not prevent it.

Two apps are built on the skeleton:
- **Agent Witness**: a provable record of every action an AI agent takes, fed by Kiro hooks.
- **Invoice Trail**: a provable edit history of GST invoices for small businesses in India and their accountants (CAs). Invoices are cancelled, never deleted.

Category: Kiroween 2026 Skeleton Crew. The skeleton lives in `skeleton/`, the apps in `apps/agent-witness/` and `apps/invoice-trail/`.

Claims must stay honest: always say "without being detected" and "once confirmed"; never claim prevention or absolute immutability.
