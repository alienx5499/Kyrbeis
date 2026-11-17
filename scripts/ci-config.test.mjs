// Task 8.2 (H8.2, H8.3): CI runs the tests with the database required and both database URLs set.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const ci = readFileSync(new URL(".github/workflows/ci.yml", root), "utf8");
test("ci_requires_db_and_sets_both_urls", () => {
  assert.match(ci, /^ {6}KYRBEIS_REQUIRE_DB: 1$/m, "job env sets KYRBEIS_REQUIRE_DB: 1");
  assert.match(ci, /^ {6}DATABASE_URL: postgres:\/\/postgres@localhost:5432\/postgres$/m);
  assert.match(ci, /KYRBEIS_SANDBOX_DATABASE_URL=postgres:\/\/sandbox_tamper:\$\{PW\}@localhost/);
});
test("ci_has_no_literal_password", () => {
  assert.doesNotMatch(ci, /postgres:\/\/[^:@\s]+:(?!\$\{PW\})[^@\s]+@/);
});
