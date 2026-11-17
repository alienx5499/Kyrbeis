// Stop hook: starts the Witness replay in a detached process and returns at once.
// Reads event JSON from stdin (repo root = event.cwd). Always exits 0.

const fs = require("node:fs");
const path = require("node:path");
const { spawn } = require("node:child_process");

function repoRoot(raw) {
  try {
    const cwd = JSON.parse(raw).cwd;
    if (typeof cwd === "string" && cwd && fs.statSync(cwd).isDirectory()) return cwd;
  } catch {}
  return process.cwd();
}

function launch(raw) {
  try {
    const child = spawn(process.execPath, [path.join(__dirname, "witness_replay_wrap.js")], {
      cwd: repoRoot(raw),
      env: process.env,
      detached: true,
      stdio: "ignore",
    });
    child.on("error", () => {});
    child.unref();
  } catch {}
}

process.exitCode = 0;
process.on("uncaughtException", () => process.exit(0));
let raw = "";
let done = false;
function finish() {
  if (done) return;
  done = true;
  try {
    launch(raw);
  } catch {}
  process.exit(0);
}

try {
  process.stdin.setEncoding("utf8");
  process.stdin.on("data", (d) => (raw += d));
  process.stdin.on("end", finish);
  process.stdin.on("error", finish);
  process.stdin.on("close", finish);
  setTimeout(finish, 1000).unref();
} catch {
  finish();
}
