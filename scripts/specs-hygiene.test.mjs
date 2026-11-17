// Spec hygiene checks for the kiro-kit feature (K8.1, K8.2, K8.5, K8.6).
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SPECS = path.join(ROOT, ".kiro", "specs");
const REGRESSIONS = path.join(ROOT, "scripts", "regressions", "specs-hygiene.txt");
const CASES = 256;

// Specs that are still being worked on are not "finished", so their open boxes need no reason.
const IN_PROGRESS = new Set(["kiro-kit", "fix-business-create-ledger"]);

const read = (rel) => fs.readFileSync(path.join(ROOT, rel), "utf8");

function specFolders() {
  return fs
    .readdirSync(SPECS, { withFileTypes: true })
    .filter((e) => e.isDirectory() && fs.existsSync(path.join(SPECS, e.name, ".config.kiro")))
    .map((e) => e.name)
    .sort();
}

function specIds() {
  return specFolders().map((name) => {
    const cfg = JSON.parse(fs.readFileSync(path.join(SPECS, name, ".config.kiro"), "utf8"));
    return { name, id: cfg.specId };
  });
}

// Groups of folders that share one id. Entries are { name, id }.
function sharedIds(entries) {
  const byId = new Map();
  for (const { name, id } of entries) byId.set(id, [...(byId.get(id) ?? []), name]);
  return [...byId].filter(([, names]) => names.length > 1);
}

// Small seeded generator (mulberry32). No dependency.
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function savedSeeds() {
  if (!fs.existsSync(REGRESSIONS)) return [];
  return fs
    .readFileSync(REGRESSIONS, "utf8")
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => /^\d+$/.test(l))
    .map(Number);
}

function keepSeed(seed) {
  fs.mkdirSync(path.dirname(REGRESSIONS), { recursive: true });
  if (!savedSeeds().includes(seed)) fs.appendFileSync(REGRESSIONS, `${seed}\n`);
}

// Runs `prop(rand)` for CASES cases. On failure prints and keeps the seed.
function forAllSeeds(prop) {
  const fresh = Number(process.env.SPECS_HYGIENE_SEED ?? Date.now() % 2 ** 31);
  for (const seed of [...savedSeeds(), fresh]) {
    const rand = rng(seed);
    for (let i = 0; i < CASES; i++) {
      try {
        prop(rand);
      } catch (err) {
        keepSeed(seed);
        console.error(`property failed: seed=${seed} case=${i}`);
        throw err;
      }
    }
  }
}

test("every .config.kiro under .kiro/specs has a unique specId", () => {
  const shared = sharedIds(specIds());
  const lines = shared.map(([id, names]) => `${id} is shared by ${names.join(", ")}`);
  assert.deepEqual(lines, [], `shared spec ids:\n${lines.join("\n")}`);
});

test("property: two different spec folders never share a specId", () => {
  // proves K8.1, K3.1
  // Feature: kiro-kit, Property 8
  const entries = specIds();
  assert.ok(entries.length > 1, "expected more than one spec folder");
  forAllSeeds((rand) => {
    const i = Math.floor(rand() * entries.length);
    let j = Math.floor(rand() * (entries.length - 1));
    if (j >= i) j += 1;
    assert.notEqual(
      entries[i].id,
      entries[j].id,
      `${entries[i].name} and ${entries[j].name} share ${entries[i].id}`,
    );
  });
});

test("property: the duplicate finder agrees with a pairwise check", () => {
  // proves K8.1, K3.1
  // Feature: kiro-kit, Property 8
  forAllSeeds((rand) => {
    const n = 2 + Math.floor(rand() * 8);
    const pool = 1 + Math.floor(rand() * 12);
    const entries = Array.from({ length: n }, (_, k) => ({
      name: `spec-${k}`,
      id: `id-${Math.floor(rand() * pool)}`,
    }));
    let pairwise = false;
    for (let a = 0; a < n; a++)
      for (let b = a + 1; b < n; b++) if (entries[a].id === entries[b].id) pairwise = true;
    assert.equal(sharedIds(entries).length > 0, pairwise);
  });
});

const BOX = /^(\s*)- \[([ x~-])\] /;

// Returns a message for each unticked box that lacks exactly one reason line under it.
function boxesWithoutReason(text) {
  const lines = text.split("\n");
  const problems = [];
  lines.forEach((line, i) => {
    const m = BOX.exec(line);
    if (!m || m[2] === "x") return;
    const indent = m[1].length;
    const reasons = [];
    for (let k = i + 1; k < lines.length; k++) {
      const next = lines[k];
      if (next.trim() === "") break;
      const ind = next.length - next.trimStart().length;
      if (ind <= indent || BOX.test(next) || /^#/.test(next)) break;
      const t = next.trim();
      if (t.startsWith("_Requirements") || t.startsWith("- _Requirements")) continue;
      reasons.push(next.trim());
    }
    if (reasons.length !== 1)
      problems.push(
        `line ${i + 1} has ${reasons.length} reason lines: ${line.trim().slice(0, 60)}`,
      );
  });
  return problems;
}

test("each unticked box in a finished spec has exactly one reason line under it", () => {
  const found = [];
  for (const name of specFolders()) {
    if (IN_PROGRESS.has(name)) continue;
    const file = path.join(SPECS, name, "tasks.md");
    if (!fs.existsSync(file)) continue;
    for (const p of boxesWithoutReason(fs.readFileSync(file, "utf8")))
      found.push(`${name}/tasks.md ${p}`);
  }
  assert.deepEqual(found, [], `boxes without one reason line:\n${found.join("\n")}`);
});

test("the box checker counts reason lines as written", () => {
  const ok = "- [ ] 1. a\n  - skipped: no docker\n- [x] 2. b\n";
  const none = "- [ ] 1. a\n- [x] 2. b\n";
  const two = "- [ ] 1. a\n  - one\n  - two\n";
  const reqs = "- [ ] 1. a\n  - skipped: no docker\n  - _Requirements: X1.1_\n";
  assert.deepEqual(boxesWithoutReason(ok), []);
  assert.equal(boxesWithoutReason(none).length, 1);
  assert.equal(boxesWithoutReason(two).length, 1);
  assert.deepEqual(boxesWithoutReason(reqs), []);
});

test(".kiroignore has the six rules and keeps the secret rules", () => {
  const rules = new Set(
    read(".kiroignore")
      .split("\n")
      .map((l) => l.trim())
      .filter((l) => l && !l.startsWith("#")),
  );
  const six = [
    "target/",
    "node_modules/",
    ".next/",
    "fixtures/api/",
    "witness.local.jsonl",
    "witness.replay.log",
  ];
  const secret = [".env*", "*.pem", "*.key"];
  const missing = six.filter((r) => !rules.has(r));
  assert.deepEqual(missing, [], `missing rules: ${missing.join(", ")}`);
  // `.env*` may be written as `.env` plus `.env.*`.
  assert.ok(rules.has(".env*") || (rules.has(".env") && rules.has(".env.*")), "env rule missing");
  for (const r of secret.slice(1)) assert.ok(rules.has(r), `secret rule missing: ${r}`);
});

const FIXTURES = "skeleton/crates/kyrbeis-ots/tests/fixtures";

test("fixtures README names a source and a licence for each fixture file", () => {
  const files = fs
    .readdirSync(path.join(ROOT, FIXTURES))
    .filter((f) => f !== "README.md" && !f.startsWith("."));
  assert.ok(files.length > 0, "no fixture files found");
  const rows = read(`${FIXTURES}/README.md`)
    .split("\n")
    .filter((l) => l.startsWith("|"))
    .map((l) => l.split("|").map((c) => c.trim()));
  for (const f of files) {
    const row = rows.find((cells) => cells.some((c) => c.includes(`\`${f}\``)));
    assert.ok(row, `README has no row for ${f}`);
    // Columns: leading empty, file, source, licence. A fixture row needs both.
    const filled = row.filter((c) => c !== "");
    assert.ok(filled.length >= 3, `row for ${f} needs a source and a licence`);
    assert.match(
      row.join(" "),
      /licen[cs]e|LGPL|MIT|Apache|public/i,
      `row for ${f} names no licence`,
    );
  }
  const header = rows.find((c) => /source/i.test(c.join(" ")) && /licen[cs]e/i.test(c.join(" ")));
  assert.ok(header, "README has no table with Source and Licence columns");
});

test("fixtures README has no placeholder, Status section or How to obtain section", () => {
  const text = read(`${FIXTURES}/README.md`);
  assert.doesNotMatch(text, /to be filled in by the user/i);
  assert.doesNotMatch(text, /^\s*#+\s*status\b/im);
  assert.doesNotMatch(text, /^\s*status\s*:/im);
  assert.doesNotMatch(text, /^\s*#+\s*how to obtain/im);
});
