---
inclusion: fileMatch
fileMatchPattern: ["apps/<name>/**"]
---
# Hashing rules for an app

An app never hashes revisions itself. The ledger does it. If your app code touches digests, proofs or canonical JSON, follow the repo rules and never invent crypto.

- Rules: `.kiro/steering/hashing.md` (repo-relative path, from the repo root).
- Reference values for both Rust and TypeScript: `skeleton/vectors/vectors.json`.
- Use `kyrbeis-hash` in Rust and `@kyrbeis/hash` in TypeScript. Do not copy their code.
- Send data to the ledger as integers below 2^53 and strings. No floats.
- Any change to these rules must keep `skeleton/vectors/vectors.json` passing in both languages.
