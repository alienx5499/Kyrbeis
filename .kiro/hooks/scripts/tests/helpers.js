// Shared helpers for the Witness hook script tests (not a test file).
//
// Run all hook script tests from the repo root:
//   node --test .kiro/hooks/scripts/tests/
//
// Script interfaces under test (tasks 11.2 and 11.3 implement the last two):
//
// witness_local.js   stdin: JSON event { cwd, tool_name, tool_input, tool_response }.
//                    The repo root is event.cwd. Appends one Line to
//                    <root>/witness.local.jsonl. Always exits 0.
// witness_stop.js    stdin: JSON event { cwd }. Repo root is event.cwd.
//                    Spawns `node witness_replay_wrap.js` with detached:true,
//                    stdio:"ignore", unref(), cwd = repo root, then exits 0 at
//                    once. Env passes through unchanged. Always exits 0.
// witness_replay_wrap.js
//                    cwd = repo root. Runs `<bin> replay` and waits, where <bin>
//                    is env WITNESS_BIN when set, else `witness` on PATH, else
//                    `cargo run -q -p witness --`. On a non-zero exit it appends
//                    {"kind":"replay_failed","at":"<UTC seconds Z>"}; when the
//                    spawn itself fails it appends {"kind":"spawn_failed",...}.
//                    The log is <WITNESS_REPLAY_LOG_DIR or cwd>/witness.replay.log.
//                    No stderr text or env value is ever logged. Always exits 0.

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawn } = require("node:child_process");

const SCRIPTS = path.resolve(__dirname, "..");
const REPO = path.resolve(SCRIPTS, "..", "..", "..");
const AT_RE = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;

function tmpRepo() {
  return fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), "witness-hook-")));
}

function rmrf(dir) {
  fs.rmSync(dir, { recursive: true, force: true });
}

// Runs a script as a child process; resolves with timing and output.
function run(script, { stdin = "", cwd, env = {} } = {}) {
  return new Promise((resolve) => {
    const started = Date.now();
    const child = spawn(process.execPath, [path.join(SCRIPTS, script)], {
      cwd,
      env: { ...process.env, ...env },
      stdio: ["pipe", "pipe", "pipe"],
    });
    let stdout = "";
    let stderr = "";
    child.stdout.on("data", (d) => (stdout += d));
    child.stderr.on("data", (d) => (stderr += d));
    child.on("close", (code, signal) =>
      resolve({ code, signal, stdout, stderr, ms: Date.now() - started, pid: child.pid }),
    );
    child.stdin.on("error", () => {});
    child.stdin.end(stdin);
  });
}

function event(root, toolInput, extra = {}) {
  return JSON.stringify({
    cwd: root,
    tool_name: "fs_write",
    tool_input: toolInput,
    tool_response: { ok: true },
    ...extra,
  });
}

function readLines(file) {
  if (!fs.existsSync(file)) return [];
  return fs.readFileSync(file, "utf8").split("\n").filter(Boolean);
}

// Writes an executable shell stub and returns its path.
function stub(dir, name, body) {
  const file = path.join(dir, name);
  fs.writeFileSync(file, `#!/bin/sh\n${body}\n`, { mode: 0o755 });
  return file;
}

module.exports = { SCRIPTS, REPO, AT_RE, tmpRepo, rmrf, run, event, readLines, stub };
