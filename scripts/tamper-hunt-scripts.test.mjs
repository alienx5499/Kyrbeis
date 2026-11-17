// Checks for the tamper-hunt helper scripts: last-run, preflight, stack.sh, seed.mjs.
// Split from tamper-hunt.test.mjs to keep each file under 280 lines.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";
import { ATTACKS, ROOT, read } from "./support/tamper-hunt.mjs";

// Imports last-run.mjs; a missing file fails with its path.
async function lastRun() {
  const rel = "scripts/tamper-hunt/last-run.mjs";
  assert.ok(fs.existsSync(path.join(ROOT, rel)), `missing file: ${rel}`);
  return import(pathToFileURL(path.join(ROOT, rel)).href);
}

const evidence = (over = {}) => ({
  attacks: ATTACKS.map((attack, i) => ({
    attack,
    reported: `finding ${i + 1} at revision ${i + 1}`,
    detected: true,
    ...over,
  })),
});

test("last-run output has exactly five rows of three fields", async () => {
  const { renderLastRun } = await lastRun();
  const rows = renderLastRun(evidence())
    .split("\n")
    .filter((l) => l.startsWith("|"))
    .slice(2); // header and divider
  assert.equal(rows.length, 5, "last-run table must have five attack rows");
  for (const row of rows) {
    assert.equal(row.split("|").length - 2, 3, `row is not three fields: ${row}`);
    assert.ok(/\b(pass|fail)\b/.test(row), `row has neither pass nor fail: ${row}`);
  }
});

test("last-run refuses a connection string and an outside path", async () => {
  const { writeLastRun } = await lastRun();
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "tamper-hunt-"));
  try {
    const cases = [
      { reported: "saw postgres://user:pw@db.example/ledger" },
      { reported: "read /Users/someone/file" },
    ];
    for (const bad of cases) {
      const src = path.join(dir, "evidence.json");
      const out = path.join(dir, "last-run.md");
      fs.writeFileSync(src, JSON.stringify(evidence(bad)));
      assert.throws(() => writeLastRun(src, out), /connection string|outside path|database URL/);
      assert.ok(!fs.existsSync(out), "last-run.md was written despite a refused value");
    }
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("preflight with TAMPER_DATABASE_URL unset or empty exits non-zero, names it, starts no client", () => {
  const script = path.join(ROOT, "scripts/tamper-hunt/preflight.mjs");
  assert.ok(fs.existsSync(script), "missing file: scripts/tamper-hunt/preflight.mjs");
  const emptyBin = fs.mkdtempSync(path.join(os.tmpdir(), "no-bin-"));
  try {
    for (const value of [undefined, ""]) {
      const env = { PATH: emptyBin };
      if (value !== undefined) env.TAMPER_DATABASE_URL = value;
      const run = spawnSync(process.execPath, [script], { env, encoding: "utf8" });
      assert.notEqual(run.status, 0, "preflight exited zero without TAMPER_DATABASE_URL");
      assert.ok(
        `${run.stdout}${run.stderr}`.includes("TAMPER_DATABASE_URL"),
        "preflight message does not name TAMPER_DATABASE_URL",
      );
    }
  } finally {
    fs.rmSync(emptyBin, { recursive: true, force: true });
  }
  const source = fs.readFileSync(script, "utf8");
  assert.ok(
    !/from\s+["'](pg|postgres|node:child_process)["']|psql|require\(["']pg["']\)/.test(source),
    "preflight source can start a database client",
  );
});
test("stack.sh can re-derive the stack variables in a new shell", () => {
  const src = read("scripts/tamper-hunt/stack.sh");
  assert.match(src, /^\s*env\)/m, "stack.sh has no env subcommand");
  const header = src.split("\n").slice(0, 14).join("\n");
  assert.ok(header.includes("stack.sh env"), "header does not document stack.sh env");
  const out = spawnSync("bash", [path.join(ROOT, "scripts/tamper-hunt/stack.sh"), "bogus"], {
    encoding: "utf8",
  });
  assert.notEqual(out.status, 0);
  assert.match(out.stderr, /up\|down\|env/);
});
test("stack.sh env refuses to print secrets to a terminal", () => {
  // TH_FORCE_TTY=1 makes the check behave as if stdout were a terminal.
  const out = spawnSync("bash", [path.join(ROOT, "scripts/tamper-hunt/stack.sh"), "env"], {
    env: { PATH: process.env.PATH, TH_FORCE_TTY: "1" },
    encoding: "utf8",
  });
  assert.notEqual(out.status, 0, "env exited zero on a terminal");
  assert.match(out.stderr, /never print|terminal/i);
  assert.equal(out.stdout, "", "env printed something on a terminal");
  assert.ok(
    read("scripts/tamper-hunt/stack.sh").includes("TH_FORCE_TTY"),
    "header must document TH_FORCE_TTY",
  );
});
test("seed.mjs writes UUID document ids, which the API requires", () => {
  const src = read("scripts/tamper-hunt/seed.mjs");
  assert.ok(src.includes("randomUUID"), "seed.mjs must use UUID document ids");
  assert.ok(!src.includes("`doc-"), "seed.mjs must not use doc-N ids");
});
