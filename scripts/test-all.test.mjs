// Task 3.1 (H16.1 to H16.6): the test-all script cleans up, requires the database, hides passwords.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const script = readFileSync(new URL("scripts/test-all.sh", root), "utf8");
const lines = script.split("\n");

test("script_has_trap_require_db_and_no_password", () => {
  assert.match(script, /^set -euo pipefail$/m);
  assert.match(script, /^trap .*down -v.* EXIT$/m);
  assert.match(script, /^export KYRBEIS_REQUIRE_DB=1$/m);
  assert.match(script, /docker info/);
  assert.match(script, /openssl rand/);
  const trapAt = lines.findIndex((l) => l.startsWith("trap "));
  const upAt = lines.findIndex((l) => /\bup -d\b/.test(l));
  assert.ok(trapAt >= 0 && upAt > trapAt, "trap is set before the container starts");
  assert.ok(lines.length < 80, "script is under 80 lines");

  // No hard-coded password: no URL with credentials, no literal assignment.
  assert.doesNotMatch(script, /postgres(ql)?:\/\/[^\s:@/]+:[^\s@$]+@/);
  for (const l of lines) {
    const m = l.match(/PASSWORD\s*=\s*(\S+)/);
    if (m) assert.match(m[1], /^"?\$/, `password must come from a command or variable: ${l}`);
  }
  // No echo or printf of a password variable.
  for (const l of lines) {
    if (/^\s*(echo|printf)\b/.test(l)) assert.doesNotMatch(l, /\$\{?\w*(pass|pw|secret)/i, l);
  }
});
