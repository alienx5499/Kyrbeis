// Secret Guard cases for self_test.js. Credential-shaped samples are assembled at runtime
// so no literal key shape is committed to the repository.

const SK_PROJ = ["sk", "proj", "abcdefghijklmnopqrstuvwxyz"].join("-");
const SK_ANT = ["sk", "ant", "api03", "abcdefghijklmnopqrstuvwxyz"].join("-");
const AWS_KEY = "AK" + "IA" + "IOSFODNN7EXAMPLE";
const PEM_HEAD = "-----BEGIN " + "RSA PRIVATE" + " KEY-----";

// A literal dollar sign, so the placeholder text below is not read as a template slot.
const DOLLAR = "$";
module.exports = function secretGuardCases({ ok, run, mkEvent, assert }) {
  // ---------------------------------------------------------------------------
  // Secret Guard
  // ---------------------------------------------------------------------------
  console.log("\n=== Secret Guard ===");

  ok("postgres URL with a variable-placeholder password is allowed", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", {
        path: "cfg.rs",
        text: ["postgres://user:", DOLLAR, "{DB_PASS}", "@host/db"].join(""),
      }),
    );
    assert.strictEqual(r.exit, 0);
  });

  ok("postgres URL with real password is blocked", () => {
    // Build a credential-shaped value at runtime — nothing is committed.
    const parts = ["h0rse", "st4ple", "B4ttery"];
    const fakePass = parts.join("-"); // not a real password
    const url = `postgres://user:${fakePass}@host/db`;
    const r = run("secret_guard.js", mkEvent("fs_write", { path: "cfg.rs", text: url }));
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /Postgres/i);
    assert.ok(!r.stderr.includes(fakePass), "stderr must not contain the secret");
  });

  ok("sk-proj- key is blocked", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", { path: "a.ts", text: `const k = '${SK_PROJ}'` }),
    );
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /OpenAI/i);
    assert.ok(!r.stderr.includes(SK_PROJ.slice(0, 13)), "stderr must not contain the secret");
  });

  ok("sk-ant- key is blocked", () => {
    const r = run("secret_guard.js", mkEvent("fs_write", { path: "a.ts", text: SK_ANT }));
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /Anthropic/i);
    assert.ok(!r.stderr.includes(SK_ANT.slice(0, 12)), "stderr must not contain the secret");
  });

  ok("ghp_ GitHub token is blocked", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", { path: "a.ts", text: `const t = 'ghp_${"A".repeat(36)}'` }),
    );
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /GitHub/i);
  });

  ok("github_pat_ fine-grained token is blocked", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", { path: "a.ts", text: `github_pat_${"x".repeat(22)}` }),
    );
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /GitHub/i);
  });

  ok("AKIA AWS key is blocked", () => {
    const r = run("secret_guard.js", mkEvent("fs_write", { path: "a.ts", text: AWS_KEY }));
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /AWS/i);
  });

  ok("PEM private key block is blocked", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", { path: "a.pem", text: `${PEM_HEAD}\nMIIE...` }),
    );
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /PEM/i);
    assert.ok(!r.stderr.includes("MIIe"), "stderr must not contain key material");
  });

  ok("task-list-for-kv-hashing-kernel-spec is allowed (no false positive)", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", { path: "spec.md", text: "task-list-for-kv-hashing-kernel-spec" }),
    );
    assert.strictEqual(r.exit, 0, "must not be blocked — sk inside a word");
  });

  ok("risk-assessment-work-the-ledger-anchoring-flow is allowed", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", {
        path: "spec.md",
        text: "risk-assessment-work-the-ledger-anchoring-flow",
      }),
    );
    assert.strictEqual(r.exit, 0);
  });

  ok("secret inside unknown nested field is blocked", () => {
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", {
        path: "a.ts",
        metadata: { tags: ["prod"], credentials: { key: SK_PROJ } },
      }),
    );
    assert.strictEqual(r.exit, 2);
    assert.match(r.stderr, /OpenAI/i);
  });

  ok("stderr never contains the secret text (nested case)", () => {
    const secret = [SK_PROJ, "nested", "case", "0123456789"].join("-");
    const r = run(
      "secret_guard.js",
      mkEvent("fs_write", { path: "a.ts", nested: { deep: { val: secret } } }),
    );
    assert.strictEqual(r.exit, 2);
    assert.ok(!r.stderr.includes(secret), "secret must not appear in stderr");
  });
};
