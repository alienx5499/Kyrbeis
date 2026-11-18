// trust-fixes T13: unused dependencies are gone, CI is locked, Node is pinned.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const read = (p) => readFileSync(new URL(p, root), "utf8");

function section(toml, name) {
  const m = toml.match(new RegExp(`^\\[${name}\\]\\n([\\s\\S]*?)(?=^\\[|$(?![\\s\\S]))`, "m"));
  return m ? m[1] : "";
}

test("unused_deps_removed", () => {
  const witness = read("apps/agent-witness/crates/witness/Cargo.toml");
  assert.doesNotMatch(witness, /^uuid\b/m, "witness has no uuid dependency");
  const site = JSON.parse(read("site/web/package.json"));
  for (const name of ["@testing-library/react", "jsdom"]) {
    assert.equal(site.devDependencies?.[name], undefined, `site/web has no ${name}`);
  }
  const api = read("skeleton/crates/kyrbeis-api/Cargo.toml");
  assert.doesNotMatch(section(api, "dependencies"), /^tower\s*=/m, "tower is dev-only");
  assert.match(section(api, "dev-dependencies"), /^tower\s*=.*util/m, "dev tower keeps util");
  const audit = read(".cargo/audit.toml");
  assert.match(audit, /RUSTSEC-2026-0459/);
  assert.match(audit, /RUSTSEC-2023-0071/);
  assert.match(audit, /cargo issue 10801/);
});

test("ci_uses_locked_and_node_pin", () => {
  const ci = read(".github/workflows/ci.yml");
  const cmds = ci.split("\n").filter((l) => /^\s*- run: cargo /.test(l));
  assert.ok(cmds.length > 0);
  for (const l of cmds) {
    if (/cargo fmt\b/.test(l)) continue; // fmt does not take --locked
    assert.match(l, /--locked\b/, `locked: ${l.trim()}`);
  }
  assert.ok(existsSync(new URL(".nvmrc", root)), ".nvmrc exists");
  const major = read(".nvmrc").trim();
  assert.match(major, /^\d+$/, ".nvmrc holds one major version");
  const next = String(Number(major) + 1);
  assert.equal(JSON.parse(read("package.json")).engines?.node, `>=${major} <${next}`);
  assert.match(ci, new RegExp(`node-version: ${major}\\b`), "CI uses the pinned Node");
});
