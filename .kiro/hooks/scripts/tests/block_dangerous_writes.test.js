// Tests for block_dangerous_writes.js: rules 1-3 ignore case (T1).
// Run: node --test .kiro/hooks/scripts/tests/block_dangerous_writes.test.js
const test = require("node:test");
const assert = require("node:assert/strict");
const { tmpRepo, rmrf, run, event } = require("./helpers");

async function exitCode(root, p) {
  const r = await run("block_dangerous_writes.js", {
    stdin: event(root, { path: p }),
    cwd: root,
  });
  return r;
}

test("dangerous_writes_block_any_case", async () => {
  const root = tmpRepo();
  try {
    for (const p of [".ENV", ".Env.Local", "X.PEM", "a.KEY", "Secrets/x"]) {
      const r = await exitCode(root, p);
      assert.equal(r.code, 2, `${p} must exit 2`);
      assert.ok(r.stderr.includes(p), `${p} must be shown as written`);
    }
    for (const p of [".ENV.EXAMPLE", ".env.example"]) {
      const r = await exitCode(root, p);
      assert.equal(r.code, 0, `${p} must not block`);
    }
  } finally {
    rmrf(root);
  }
});
