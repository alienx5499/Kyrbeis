// Tests for secret_guard.js: export guard and unchanged hook behaviour (K1.11).
// Run: node --test .kiro/hooks/scripts/tests/
const test = require("node:test");
const assert = require("node:assert/strict");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { run, SCRIPTS } = require("./helpers");

test("secret_guard exposes SECRET_PATTERNS when required", () => {
  // Required in a child with empty stdin, so a script without the guard cannot hang the runner.
  const file = path.join(SCRIPTS, "secret_guard.js");
  const code = `const m = require(${JSON.stringify(file)});
    const p = m && m.SECRET_PATTERNS;
    console.log(JSON.stringify(Array.isArray(p) ? p.map((x) => [typeof x.label, x.re instanceof RegExp]) : null));`;
  const out = execFileSync(process.execPath, ["-e", code], { input: "", encoding: "utf8" });
  const shapes = JSON.parse(out.trim().split("\n").pop());
  assert.ok(shapes !== null, "SECRET_PATTERNS is undefined");
  assert.ok(shapes.length > 0);
  for (const [labelType, isRe] of shapes) {
    assert.equal(labelType, "string");
    assert.equal(isRe, true);
  }
});

test("secret_guard as a hook still blocks a planted secret with exit 2", async () => {
  const planted = `key ${"AKIA"}${"A".repeat(16)}`;
  const r = await run("secret_guard.js", {
    stdin: JSON.stringify({ tool_input: { text: planted } }),
  });
  assert.equal(r.code, 2);
  assert.match(r.stderr, /AWS access key ID/);
  assert.ok(!r.stderr.includes(planted));
});

test("secret_guard as a hook still allows clean input with exit 0", async () => {
  const r = await run("secret_guard.js", {
    stdin: JSON.stringify({ tool_input: { text: `hello $${"{"}DATABASE_URL}` } }),
  });
  assert.equal(r.code, 0);
  assert.equal(r.stderr, "");
});
