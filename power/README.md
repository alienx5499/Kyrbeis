# Kyrbeis power

Gives an agent six tools to write to and check a Kyrbeis ledger, plus two skills.
Kyrbeis detects tampering. It does not prevent it. Once a digest is confirmed on
Bitcoin, a rewrite of that history cannot happen without being detected.

## Set up

1. Install the power in Kiro from this `power/` folder.
2. Build the MCP server and put `kyrbeis-mcp` on your PATH:
   `cargo install --path skeleton/crates/kyrbeis-mcp`.
3. Set the variables in your shell or a local `.env` (never commit it):
   - `KYRBEIS_API_URL`: the base URL of the Kyrbeis API (required).
   - `KYRBEIS_API_TOKEN`: the write token (only `record_fact` needs it).

## Tools

`record_fact`, `history`, `head`, `verify`, `get_digest`, `prove`.

## Skills

- `record-agent-actions`: record each agent action as a revision.
- `verify-history`: check a ledger and read the result.
