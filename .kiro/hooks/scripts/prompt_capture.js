#!/usr/bin/env node
// UserPromptSubmit hook — Prompt Capture
//
// Writes a small flag file to the OS temp folder when the user's message
// contains the exact phrase "update vectors". Deletes it otherwise.
// Flag name includes the session ID so concurrent sessions don't collide.
// Nothing from the prompt is written to disk.

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

function flagPath(sessionId) {
  return path.join(os.tmpdir(), `kiro_update_vectors_${sessionId}.flag`);
}

let raw = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("end", () => {
  let event;
  try {
    event = JSON.parse(raw);
  } catch {
    process.exit(0);
  }

  const sessionId = event.session_id || "unknown";
  const prompt = event.prompt || "";
  const flag = flagPath(sessionId);

  if (prompt.includes("update vectors")) {
    fs.writeFileSync(flag, "");
  } else {
    try {
      fs.unlinkSync(flag);
    } catch {
      /* already absent — fine */
    }
  }
});
