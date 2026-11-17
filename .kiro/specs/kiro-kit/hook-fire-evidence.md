# Hook fire evidence (task 11.2)

Rule used: a hook counts as fired only if a log line from its own script shows it. A manual script run is labelled as such and is not a firing. This run was done by a sub-agent session, so hooks may not fire for its own tool use.

## witness (PostToolUse, `witness_local.js`): FIRED

- Trigger: one `read_file` call on `.kiro/hooks/scripts/witness_local.js` in this session.
- Evidence: line 12144 of `witness.local.jsonl` (gitignored), written by the script, one line for the one call:

```
{"tool":"read_file","path":".kiro/hooks/scripts/witness_local.js","input_sha256":"8fc7557d1ed2962c8c007d1bb03f848c7ae6510feecbdb83e95cc39d1637c087","output_sha256":"e881cdbe3814efccc32358803e71e9f5e6b4b1f80147a3dae0dd939adec615ff","at":"2026-11-16T07:15:30Z"}
```

- Older lines for the same path are from 2026-11-10, so this line is the new one. The line holds a tool name, a repo-relative path and hashes only.
- The `Stop` half of `witness.json` (`witness_stop.js`) was not fired: the session did not end. No evidence.

## tests-after-task (PostTaskExec): no evidence

- Tried: looked for a firing. The orchestrator, not this session, runs task transitions, and the script writes no log file. It only prints to stdout.
- Manual script run (not a firing): in an empty temp git repo, `node .kiro/hooks/scripts/tests_after_task.js` printed `no crate changed`.

## tests-on-save (PostFileSave): no evidence

- Tried: read the hook and script. The script writes no log. It prints only failure lines, so a passing run prints nothing. I did not save a `.rs` file, because the script would run `cargo test --workspace` and `cargo clippy` over the whole workspace and leave no line to record.
- Manual script run (not a firing): with an event whose `cwd` is an empty temp folder (no Cargo workspace), the script exited 0 and printed nothing, as designed.

## prompt-capture (UserPromptSubmit): no evidence

- Tried: looked for a flag file from a real prompt in the system temp folder. None found. The script writes only a flag file, never the prompt text. A sub-agent session does not submit prompts.
- Manual script run (not a firing): sample event with session `s11-2-manual` and a prompt containing "update vectors" created `kiro_update_vectors_s11-2-manual.flag` in the temp folder. A second sample event with another prompt removed it (count 0 afterwards).

## scaffold-app (PostFileCreate): no evidence in this task

- Tried: no APP.md was created under `apps/`, as instructed. `scripts/scaffold-app.mjs` prints next steps only on success and keeps no log. The real firing was task 4.4 and is not re-shown here.
- Manual script run (not a firing): `node scripts/scaffold/name-from-path.mjs` with a sample event naming `apps/demo/APP.md` printed `demo`. Nothing was scaffolded.

## MCP panel and CONTEXT7_API_KEY

- I cannot open the MCP panel from a sub-agent session. No panel result is recorded.
- What the config shows: `.kiro/settings/mcp.json` holds only the `kyrbeis` server. It has no `context7` entry and no reference to `CONTEXT7_API_KEY`. So the result is the same with the variable set to a fake value and with it unset: no context7 server is configured, and the variable is never read.
- Writes to `.kiro/settings/` are denied here. Add this by hand, as a sibling of `kyrbeis` inside `mcpServers`:

```json
"context7": {
  "url": "https://mcp.context7.com/mcp",
  "headers": { "Authorization": "Bearer ${CONTEXT7_API_KEY}" }
}
```

- After adding it, open the MCP panel once with the variable set and once unset, and record both results here.

## Cleanup

- No repo file was changed except this one. The temp folder holds no leftover flag file. No background job was started.
