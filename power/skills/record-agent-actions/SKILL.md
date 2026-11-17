---
name: record-agent-actions
description: Record each action an AI agent takes as a revision in a Kyrbeis ledger. Use when the user wants a provable trail of agent tool calls.
---

# Record agent actions

Each agent action is one tool call in one agent session. Store the tool name, the
repo-relative path and hashes, never raw content.

1. Pick the ledger for agent actions and a table such as `actions`. Use the session
   id as the document id so one session is one document.
2. For each tool call, build `data` with only: the tool name, the repo-relative
   path (or none), the SHA-256 of the input, the SHA-256 of the output, and a UTC
   timestamp. Paths outside the repo and files such as `.env*`, `*.pem` and
   `*.key` are written as `[redacted]`.
3. Call `record_fact` with the ledger, table, document id, `data`, an `actor`
   naming the agent, and an optional short `reason`. This needs `KYRBEIS_API_TOKEN`.
4. Keep the returned id. Never edit a past revision; each new action adds a
   revision.
5. To record from Kiro hooks, use the repo's witness hooks in
   `.kiro/hooks/witness.json`. They log the same fields to a local file and replay
   them to the ledger when the session stops.

Writing a fact does not make it tamper-proof at once. History is protected once
an anchor that covers it is confirmed. Use the `verify-history` skill to check.
