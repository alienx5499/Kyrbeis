// Tests for witness_local.js (W4.5, W8.1, W8.4).
// Run: node --test .kiro/hooks/scripts/tests/
// Interfaces are documented in helpers.js.

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { REPO, AT_RE, tmpRepo, rmrf, run, event, readLines } = require("./helpers");

const SCRIPT = "witness_local.js";

async function lineFor(root, raw) {
  const res = await run(SCRIPT, { cwd: root, stdin: event(root, { path: raw }) });
  assert.equal(res.code, 0);
  const lines = readLines(path.join(root, "witness.local.jsonl"));
  assert.equal(lines.length, 1);
  return JSON.parse(lines[0]);
}

async function pathFor(root, raw) {
  return (await lineFor(root, raw)).path;
}

test("hook_appends_one_line", async () => {
  const root = tmpRepo();
  try {
    const res = await run(SCRIPT, {
      cwd: root,
      stdin: event(root, { path: "src/main.rs", text: "SECRET-BODY" }),
    });
    assert.equal(res.code, 0);
    const raw = fs.readFileSync(path.join(root, "witness.local.jsonl"), "utf8");
    assert.ok(raw.endsWith("\n"));
    const lines = raw.split("\n").filter(Boolean);
    assert.equal(lines.length, 1);
    const line = JSON.parse(lines[0]);
    assert.deepEqual(Object.keys(line), ["tool", "path", "input_sha256", "output_sha256", "at"]);
    assert.equal(line.tool, "fs_write");
    assert.equal(line.path, "src/main.rs");
    assert.match(line.input_sha256, /^[0-9a-f]{64}$/);
    assert.match(line.output_sha256, /^[0-9a-f]{64}$/);
    assert.match(line.at, AT_RE);
    assert.ok(!raw.includes("SECRET-BODY"));
    // a second call appends, it does not overwrite
    await run(SCRIPT, { cwd: root, stdin: event(root, { path: "a.txt" }) });
    assert.equal(readLines(path.join(root, "witness.local.jsonl")).length, 2);
  } finally {
    rmrf(root);
  }
});

async function stateFor(root, raw) {
  const line = await lineFor(root, raw);
  fs.rmSync(path.join(root, "witness.local.jsonl"));
  return line;
}

test("hook_symlink_outside_repo_redacted", async () => {
  const root = tmpRepo();
  const outside = tmpRepo();
  try {
    fs.writeFileSync(path.join(outside, "target.txt"), "x");
    fs.symlinkSync(outside, path.join(root, "link"));
    fs.symlinkSync(path.join(outside, "target.txt"), path.join(root, "file-link.txt"));
    // D3: a symlink that leaves the repo gives the state, never the raw path.
    for (const raw of ["link/target.txt", "file-link.txt", "link/new/file.txt"]) {
      const line = await stateFor(root, raw);
      assert.equal(line.path, undefined, `raw=${raw}`);
      assert.equal(line.path_state, "outside_repo", `raw=${raw}`);
    }
    // a symlink that stays inside the repo is kept
    fs.mkdirSync(path.join(root, "real"));
    fs.symlinkSync(path.join(root, "real"), path.join(root, "inner"));
    assert.equal(await pathFor(root, "inner/a.txt"), "inner/a.txt");
  } finally {
    rmrf(root);
    rmrf(outside);
  }
});

test("hook_and_rust_agree_on_shared_cases", async () => {
  const file = path.join(
    REPO,
    "apps/agent-witness/crates/witness/tests/fixtures/redaction_cases.json",
  );
  const cases = JSON.parse(fs.readFileSync(file, "utf8"));
  assert.ok(cases.length > 0);
  const root = tmpRepo();
  const outside = tmpRepo();
  try {
    for (const { raw, expected, setup } of cases) {
      if (setup === "symlink_outside") {
        if (!fs.existsSync(path.join(root, "link-out"))) {
          fs.symlinkSync(outside, path.join(root, "link-out"));
        }
      } else assert.equal(setup, undefined, `unknown setup ${setup}`);
      const line = await stateFor(root, raw);
      if (expected === "Redacted") assert.equal(line.path, "[redacted]", `raw=${raw}`);
      else if (expected === "Repo") assert.equal(line.path, raw, `raw=${raw}`);
      else if (expected === "OutsideRepo") {
        // only the state is kept, never the raw path (H12)
        assert.equal(line.path, undefined, `raw=${raw}`);
        assert.equal(line.path_state, "outside_repo", `raw=${raw}`);
      } else assert.fail(`unknown expected ${expected}`);
    }
  } finally {
    rmrf(root);
    rmrf(outside);
  }
});

test("hook_always_exits_zero (witness_local.js)", async () => {
  const root = tmpRepo();
  try {
    for (const stdin of ["", "not json", "{", "null", "[]", '{"cwd":42}', '{"tool_input":null}']) {
      const res = await run(SCRIPT, { cwd: root, stdin });
      assert.equal(res.code, 0, `stdin=${JSON.stringify(stdin)}`);
    }
    // unwritable journal: the journal path is a directory
    fs.mkdirSync(path.join(root, "witness.local.jsonl"));
    const res = await run(SCRIPT, { cwd: root, stdin: event(root, { path: "a.txt" }) });
    assert.equal(res.code, 0);
    // repo root that does not exist
    const missing = path.join(os.tmpdir(), "witness-hook-missing-dir-xyz");
    const res2 = await run(SCRIPT, { cwd: root, stdin: event(missing, { path: "a.txt" }) });
    assert.equal(res2.code, 0);
  } finally {
    rmrf(root);
  }
});
