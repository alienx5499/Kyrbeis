// S1: the hooks share one secret-name rule (secret_names.js).
// Run: node --test .kiro/hooks/scripts/tests/secret_names.test.js
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { SCRIPTS, REPO } = require("./helpers");

const FIXTURE = path.join(
  REPO,
  "apps/agent-witness/crates/witness/tests/fixtures/redaction_cases.json",
);

test("hooks_share_one_secret_rule", () => {
  // A file holds the pattern list when it names all three secret shapes.
  // Self-test drivers only feed those names as sample input, so they are not scanned.
  const holders = fs
    .readdirSync(SCRIPTS)
    .filter((f) => f.endsWith(".js") && !f.startsWith("self_test"))
    .filter((f) => {
      const src = fs.readFileSync(path.join(SCRIPTS, f), "utf8");
      return /\.env/.test(src) && /\.pem/.test(src) && /\.key/.test(src);
    });
  assert.deepEqual(holders, ["secret_names.js"]);
  for (const user of ["block_dangerous_writes.js", "witness_local.js"]) {
    const src = fs.readFileSync(path.join(SCRIPTS, user), "utf8");
    assert.match(
      src,
      /require\(["']\.\/secret_names(\.js)?["']\)/,
      `${user} must require secret_names`,
    );
  }
});

test("secret_name_table", () => {
  const { isSecretName } = require(path.join(SCRIPTS, "secret_names.js"));
  const rows = JSON.parse(fs.readFileSync(FIXTURE, "utf8"));
  const base = (raw) => raw.split("/").pop();
  // Rows with a backslash are redacted for a path-shape reason, not a secret name.
  const secret = rows.filter((r) => r.expected === "Redacted" && !r.raw.includes("\\"));
  const plain = rows.filter((r) => r.expected !== "Redacted");
  assert.ok(secret.length > 0);
  for (const r of secret) assert.equal(isSecretName(base(r.raw)), true, `secret: ${r.raw}`);
  for (const r of plain) assert.equal(isSecretName(base(r.raw)), false, `not secret: ${r.raw}`);
  assert.equal(isSecretName(".env.example"), false);
  assert.equal(isSecretName("SERVER.PEM"), true);
});
