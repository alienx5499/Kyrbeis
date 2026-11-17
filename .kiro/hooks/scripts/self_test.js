#!/usr/bin/env node
// Self-test for all hook scripts.
// Run: node .kiro/hooks/scripts/self_test.js
// Uses only Node built-in modules. No test framework needed.

const assert = require("assert");
const cp = require("child_process");
const crypto = require("crypto");
const fs = require("fs");
const os = require("os");
const path = require("path");

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

const SCRIPTS = path.resolve(__dirname);
const SESSION = "self-test-" + crypto.randomBytes(4).toString("hex");

// Temp dir used as a fake repo root — cleaned up at the end.
const TMP = fs.mkdtempSync(path.join(os.tmpdir(), "kiro-self-test-"));

// Create fake repo structure inside TMP.
fs.mkdirSync(path.join(TMP, "skeleton", "vectors"), { recursive: true });
fs.mkdirSync(path.join(TMP, "skeleton", "crates", "my-crate", "src"), { recursive: true });
fs.mkdirSync(path.join(TMP, "secrets"), { recursive: true });

let passed = 0;
let failed = 0;

function run(script, eventObj) {
  const r = cp.spawnSync("node", [path.join(SCRIPTS, script)], {
    input: JSON.stringify(eventObj),
    encoding: "utf8",
    stdio: "pipe",
  });
  return { exit: r.status, stdout: r.stdout || "", stderr: r.stderr || "" };
}

function mkEvent(toolName, toolInput, extra = {}) {
  return {
    hook_event_name: "PreToolUse",
    session_id: SESSION,
    cwd: TMP,
    tool_name: toolName,
    tool_input: toolInput,
    ...extra,
  };
}

function mkPostEvent(toolName, toolInput, toolResponse = {}) {
  return {
    hook_event_name: "PostToolUse",
    session_id: SESSION,
    cwd: TMP,
    tool_name: toolName,
    tool_input: toolInput,
    tool_response: toolResponse,
  };
}

function ok(label, fn) {
  try {
    fn();
    console.log("  PASS", label);
    passed++;
  } catch (e) {
    console.log("  FAIL", label, "—", e.message);
    failed++;
  }
}

function flagFile() {
  return path.join(os.tmpdir(), `kiro_update_vectors_${SESSION}.flag`);
}
function clearFlag() {
  try {
    fs.unlinkSync(flagFile());
  } catch {}
}
function setFlag() {
  fs.writeFileSync(flagFile(), "");
}

// ---------------------------------------------------------------------------
// Block Dangerous Writes
// ---------------------------------------------------------------------------
console.log("\n=== Block Dangerous Writes ===");

ok("absolute path to .env inside repo is blocked", () => {
  const r = run("block_dangerous_writes.js", mkEvent("fs_write", { path: path.join(TMP, ".env") }));
  assert.strictEqual(r.exit, 2, "expected exit 2");
  assert.match(r.stderr, /Rule 1/);
});

ok(".env.local is blocked", () => {
  const r = run("block_dangerous_writes.js", mkEvent("fs_write", { path: ".env.local" }));
  assert.strictEqual(r.exit, 2);
  assert.match(r.stderr, /Rule 1/);
});

ok(".env.example is allowed", () => {
  const r = run("block_dangerous_writes.js", mkEvent("fs_write", { path: ".env.example" }));
  assert.strictEqual(r.exit, 0);
});

ok("deleting key/a.key is blocked", () => {
  const r = run("block_dangerous_writes.js", mkEvent("delete_file", { targetFile: "key/a.key" }));
  assert.strictEqual(r.exit, 2);
  assert.match(r.stderr, /Rule 2/);
});

ok("file inside secrets folder is blocked", () => {
  const r = run("block_dangerous_writes.js", mkEvent("fs_write", { path: "secrets/config.txt" }));
  assert.strictEqual(r.exit, 2);
  assert.match(r.stderr, /Rule 3/);
});

ok("vectors file is blocked without flag", () => {
  clearFlag();
  const r = run(
    "block_dangerous_writes.js",
    mkEvent("fs_write", { path: "skeleton/vectors/vectors.json" }),
  );
  assert.strictEqual(r.exit, 2);
  assert.match(r.stderr, /Rule 4/);
});

ok("after prompt-capture receives 'update vectors', vectors file is allowed", () => {
  // Simulate prompt-capture setting the flag.
  const promptEvent = {
    hook_event_name: "UserPromptSubmit",
    session_id: SESSION,
    cwd: TMP,
    prompt: "please update vectors now",
  };
  run("prompt_capture.js", promptEvent);
  assert.ok(fs.existsSync(flagFile()), "flag should exist");
  const r = run(
    "block_dangerous_writes.js",
    mkEvent("fs_write", { path: "skeleton/vectors/vectors.json" }),
  );
  assert.strictEqual(r.exit, 0, "should be allowed with flag set");
});

ok("after message without 'update vectors', vectors file is blocked again", () => {
  // Simulate prompt-capture clearing the flag.
  const promptEvent = {
    hook_event_name: "UserPromptSubmit",
    session_id: SESSION,
    cwd: TMP,
    prompt: "just a regular message",
  };
  run("prompt_capture.js", promptEvent);
  assert.ok(!fs.existsSync(flagFile()), "flag should be gone");
  const r = run(
    "block_dangerous_writes.js",
    mkEvent("fs_write", { path: "skeleton/vectors/vectors.json" }),
  );
  assert.strictEqual(r.exit, 2);
  assert.match(r.stderr, /Rule 4/);
});

ok("normal Rust file under skeleton/crates is allowed", () => {
  const r = run(
    "block_dangerous_writes.js",
    mkEvent("fs_write", { path: "skeleton/crates/my-crate/src/lib.rs" }),
  );
  assert.strictEqual(r.exit, 0);
});

ok("smart_relocate whose destinationPath is .env is blocked", () => {
  const r = run(
    "block_dangerous_writes.js",
    mkEvent("smart_relocate", {
      sourcePath: "docs/readme.md",
      destinationPath: ".env",
    }),
  );
  assert.strictEqual(r.exit, 2);
  assert.match(r.stderr, /Rule 1/);
});

require("./self_test_secret.js")({ ok, run, mkEvent, mkPostEvent, assert, SCRIPTS, TMP, SESSION });

// ---------------------------------------------------------------------------
// Witness Local
// ---------------------------------------------------------------------------
console.log("\n=== Witness Local ===");

const witnessFile = path.join(TMP, "witness.local.jsonl");

// Helper: run witness and parse the last appended line.
function witnessLine(toolInput, toolResponse = {}, toolName = "fs_write") {
  run("witness_local.js", mkPostEvent(toolName, toolInput, toolResponse));
  const lines = fs.readFileSync(witnessFile, "utf8").trim().split("\n");
  return JSON.parse(lines[lines.length - 1]);
}

// Clear witness file before tests.
try {
  fs.unlinkSync(witnessFile);
} catch {}

ok("each call appends exactly one line", () => {
  run("witness_local.js", mkPostEvent("fs_write", { path: "docs/x.md" }));
  run("witness_local.js", mkPostEvent("fs_write", { path: "docs/y.md" }));
  const lines = fs.readFileSync(witnessFile, "utf8").trim().split("\n");
  assert.strictEqual(lines.length, 2);
});

// Reset for remaining tests.
try {
  fs.unlinkSync(witnessFile);
} catch {}

ok("fields are tool, path, input_sha256, output_sha256, at — in order", () => {
  const d = witnessLine({ path: "docs/z.md", text: "hi" });
  const keys = Object.keys(d);
  assert.deepStrictEqual(keys, ["tool", "path", "input_sha256", "output_sha256", "at"]);
});

ok("path is absent when there is no path field", () => {
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const d = witnessLine({ command: "cargo test" }, {}, "execute_bash");
  assert.ok(!("path" in d), "path should be absent");
  assert.deepStrictEqual(Object.keys(d), ["tool", "input_sha256", "output_sha256", "at"]);
});

ok("a secret path is written as [redacted]", () => {
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const d = witnessLine({ path: path.join(TMP, ".env") });
  assert.strictEqual(d.path, "[redacted]");
});

ok("a path outside repo is written as [redacted]", () => {
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const d = witnessLine({ path: "/etc/passwd" });
  assert.strictEqual(d.path, "[redacted]");
});

ok("same input with keys in different order gives same input_sha256", () => {
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const d1 = witnessLine({ path: "a.rs", text: "hello", extra: { b: 2, a: 1 } });
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const d2 = witnessLine({ text: "hello", extra: { a: 1, b: 2 }, path: "a.rs" });
  assert.strictEqual(
    d1.input_sha256,
    d2.input_sha256,
    `hashes differ: ${d1.input_sha256} vs ${d2.input_sha256}`,
  );
});

ok("at matches YYYY-MM-DDThh:mm:ssZ", () => {
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const d = witnessLine({ path: "src/lib.rs" });
  assert.match(d.at, /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/);
});

ok("line never contains raw input text", () => {
  try {
    fs.unlinkSync(witnessFile);
  } catch {}
  const secret = "this-is-raw-input-content";
  const d = witnessLine({ path: "src/lib.rs", text: secret });
  const lineStr = JSON.stringify(d);
  assert.ok(!lineStr.includes(secret), "raw text must not appear in witness line");
});

// ---------------------------------------------------------------------------
// Cleanup
// ---------------------------------------------------------------------------
clearFlag();
// Remove temp witness files and dir.
try {
  fs.unlinkSync(witnessFile);
} catch {}
function rmrf(p) {
  if (!fs.existsSync(p)) return;
  for (const e of fs.readdirSync(p)) rmrf(path.join(p, e));
  try {
    fs.rmdirSync(p);
  } catch {
    fs.unlinkSync(p);
  }
}
rmrf(TMP);

// ---------------------------------------------------------------------------
// Summary
// ---------------------------------------------------------------------------
const total = passed + failed;
console.log(`\n${passed}/${total} passed${failed > 0 ? `, ${failed} FAILED` : ""}`);
process.exit(failed > 0 ? 1 : 0);
