// proves H5.3
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), "utf8");

test("render_sets_trusted_proxy", () => {
  const lines = read("render.yaml").split("\n");
  const at = lines.findIndex((l) => l.trim() === "- key: KYRBEIS_TRUSTED_PROXY");
  assert.notEqual(at, -1, "render.yaml must declare KYRBEIS_TRUSTED_PROXY");
  assert.equal(lines[at + 1].trim(), 'value: "1"');
});

test("env_example_lists_trusted_proxy_empty", () => {
  const lines = read(".env.example").split("\n");
  assert.ok(lines.some((l) => l.trim() === "KYRBEIS_TRUSTED_PROXY="));
});
