// Event builders and cleanup shared by the hook self-test.
const fs = require("node:fs");
const path = require("node:path");

function eventMakers(session, cwd) {
  const mkEvent = (toolName, toolInput, extra = {}) => ({
    hook_event_name: "PreToolUse",
    session_id: session,
    cwd,
    tool_name: toolName,
    tool_input: toolInput,
    ...extra,
  });
  const mkPostEvent = (toolName, toolInput, toolResponse = {}) => ({
    hook_event_name: "PostToolUse",
    session_id: session,
    cwd,
    tool_name: toolName,
    tool_input: toolInput,
    tool_response: toolResponse,
  });
  return { mkEvent, mkPostEvent };
}

function rmrf(p) {
  if (!fs.existsSync(p)) return;
  for (const e of fs.readdirSync(p)) rmrf(path.join(p, e));
  try {
    fs.rmdirSync(p);
  } catch {
    fs.unlinkSync(p);
  }
}

module.exports = { eventMakers, rmrf };
