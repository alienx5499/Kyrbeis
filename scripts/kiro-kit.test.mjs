// Support module tests for the kiro-kit feature (K1.11, K1.12, K5.9, K6.5, K4.13).
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { parseFrontMatter } from "./support/frontmatter.mjs";
import { checkHookFile } from "./support/hooks.mjs";
import { findSecrets, formatFindings, lineCount, walk } from "./support/scan.mjs";
import { sharedRun } from "./support/words.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const REGRESSIONS = path.join(ROOT, "scripts", "regressions", "kiro-kit.txt");
const CASES = 256;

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
// Runs `prop(rand)` for CASES cases per seed. On failure prints and keeps the seed.
function forAllSeeds(prop) {
  const fresh = Number(process.env.KIRO_KIT_SEED ?? Date.now() % 2 ** 31);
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
const pick = (rand, list) => list[Math.floor(rand() * list.length)];
const ALNUM = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const UPPER_DIGITS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const chars = (rand, set, n) =>
  Array.from({ length: n }, () => set[Math.floor(rand() * set.length)]).join("");
const WORDS = ["alpha", "ledger", "revision", "digest", "block", "table", "proof", "anchor", "tip"];
const cleanLine = (rand) =>
  Array.from({ length: 1 + Math.floor(rand() * 6) }, () => pick(rand, WORDS)).join(" ");

// Secret-looking values are built from pieces at run time, so no secret sits in this file.
const PLANTS = [
  {
    kind: "GitHub token (classic ghp_)",
    make: (r) => `token ${["ghp", "_"].join("")}${chars(r, ALNUM, 36)}`,
  },
  {
    kind: "AWS access key ID",
    make: (r) => `key ${["AK", "IA"].join("")}${chars(r, UPPER_DIGITS, 16)}`,
  },
  {
    kind: "email",
    make: (r) =>
      `mail ${chars(r, "abcdefgh", 6)}${"@"}${chars(r, "abcdefgh", 5)}.${["co", "m"].join("")}`,
  },
  {
    kind: "Postgres connection URL with password",
    make: (r) =>
      `url ${["post", "gres"].join("")}://${chars(r, "abcdefgh", 5)}:${chars(r, ALNUM, 8)}${"@"}host.invalid/db`,
  },
  {
    kind: "database URL",
    make: (r) =>
      `url ${["post", "gres"].join("")}://db.internal.invalid/${chars(r, "abcdefgh", 5)}`,
  },
  {
    kind: "outside path",
    make: (r) => `see ${["", "Users"].join("/")}/${chars(r, "abcdefgh", 6)}/notes`,
  },
  {
    kind: "outside path",
    make: (r) => `see ${["", "home"].join("/")}/${chars(r, "abcdefgh", 6)}/notes`,
  },
];

test("findSecrets returns kind and line and never the value", () => {
  const value = `${["ghp", "_"].join("")}${"a1".repeat(18)}`;
  const found = findSecrets(`first line\ntoken ${value}\nlast`);
  assert.deepEqual(found, [{ kind: "GitHub token (classic ghp_)", line: 2 }]);
  assert.ok(!JSON.stringify(found).includes(value));
  assert.deepEqual(findSecrets(["token $", "{GITHUB_TOKEN} and $", "{DATABASE_URL}"].join("")), []);
});

test("formatFindings names the file and omits the value", () => {
  const value = `${["AK", "IA"].join("")}${"A1".repeat(8)}`;
  const text = formatFindings("power/README.md", findSecrets(`x\n${value}`));
  assert.match(text, /power\/README\.md/);
  assert.match(text, /:2 /);
  assert.ok(!text.includes(value));
});

test("lineCount counts lines of a file", () => {
  const f = path.join(fs.mkdtempSync(path.join(os.tmpdir(), "kk-lines-")), "a.txt");
  fs.writeFileSync(f, "a\nb\nc\n");
  assert.equal(lineCount(f), 3);
  fs.writeFileSync(f, "a\nb");
  assert.equal(lineCount(f), 2);
  fs.writeFileSync(f, "");
  assert.equal(lineCount(f), 0);
});

test("walk lists files below a folder", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "kk-walk-"));
  fs.mkdirSync(path.join(dir, "sub"));
  fs.writeFileSync(path.join(dir, "a.md"), "x");
  fs.writeFileSync(path.join(dir, "sub", "b.md"), "y");
  assert.deepEqual(
    walk(dir)
      .map((p) => path.relative(dir, p))
      .sort(),
    ["a.md", path.join("sub", "b.md")],
  );
});

test("sharedRun finds a run of n words and ignores case", () => {
  const a = "One two Three four five six seven eight nine ten eleven";
  const b = "x one TWO three four five six seven eight nine ten y";
  assert.equal(sharedRun(a, b, 10), "one two three four five six seven eight nine ten");
  assert.equal(sharedRun(a, "one two three", 10), null);
  assert.equal(sharedRun(a, b, 11), null);
});

test("the front matter parser reads flat key: value lines", () => {
  const text =
    '---\nname: rfc6962-proofs\ndescription: "Use when editing proofs: now"\n---\nBody line\n';
  const parsed = parseFrontMatter(text);
  assert.equal(parsed.data.name, "rfc6962-proofs");
  assert.equal(parsed.data.description, "Use when editing proofs: now");
  assert.equal(parsed.body, "Body line\n");
  assert.equal(parseFrontMatter("no front matter here"), null);
});

function hookIn(dir, obj, raw) {
  const file = path.join(dir, "h.json");
  fs.writeFileSync(file, raw ?? JSON.stringify(obj));
  return checkHookFile(file, ROOT);
}
const good = () => ({
  version: "v1",
  hooks: [
    {
      name: "x",
      trigger: "PostToolUse",
      action: { type: "command", command: "node .kiro/hooks/scripts/witness_local.js" },
    },
  ],
});

test("checkHookFile accepts a good hook and rejects each bad shape", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "kk-hook-"));
  assert.deepEqual(hookIn(dir, good()), []);
  assert.ok(hookIn(dir, null, "{not json").length > 0, "bad JSON");
  const v = good();
  v.version = "v2";
  assert.ok(hookIn(dir, v).some((e) => /version/.test(e.message)));
  const n = good();
  delete n.hooks[0].name;
  assert.ok(hookIn(dir, n).some((e) => /name/.test(e.message)));
  const t = good();
  t.hooks[0].trigger = "FileSave";
  assert.ok(hookIn(dir, t).some((e) => /trigger/.test(e.message)));
  const a = good();
  a.hooks[0].action.type = "shell";
  assert.ok(hookIn(dir, a).some((e) => /action\.type/.test(e.message)));
  const s = good();
  s.hooks[0].action.command = "node .kiro/hooks/scripts/missing_script.js";
  assert.ok(hookIn(dir, s).some((e) => /missing_script\.js/.test(e.message)));
});

test("property: a planted secret is found at its line with its kind and is not echoed", () => {
  // proves K1.11, K5.9
  // Feature: kiro-kit, Property 6
  forAllSeeds((rand) => {
    const lines = Array.from({ length: 1 + Math.floor(rand() * 12) }, () => cleanLine(rand));
    assert.deepEqual(findSecrets(lines.join("\n")), [], "clean text must have no findings");
    const plant = pick(rand, PLANTS);
    const value = plant.make(rand);
    const at = Math.floor(rand() * lines.length);
    lines[at] = value;
    const found = findSecrets(lines.join("\n"));
    assert.ok(
      found.some((f) => f.line === at + 1 && f.kind === plant.kind),
      `expected ${plant.kind} at line ${at + 1}, got ${JSON.stringify(found)}`,
    );
    const message = formatFindings("some/file.md", found);
    assert.ok(message.includes("some/file.md"));
    const secretPart = value.split(" ").slice(1).join(" ");
    assert.ok(!message.includes(secretPart), "the failure message must not echo the value");
  });
});

function hookFiles() {
  const dirs = [
    path.join(ROOT, ".kiro", "hooks"),
    path.join(ROOT, "skeleton", "kiro-kit", "hooks"),
  ];
  return dirs.flatMap((d) =>
    fs.existsSync(d)
      ? fs
          .readdirSync(d)
          .filter((f) => f.endsWith(".json"))
          .map((f) => path.join(d, f))
      : [],
  );
}

test("property: every hook file resolves its script paths", () => {
  // proves K1.12, K7.9
  // Feature: kiro-kit, Property 5
  const files = hookFiles();
  assert.ok(files.length >= 5, "expected the repo hook files");
  forAllSeeds((rand) => {
    const file = pick(rand, files);
    const errors = checkHookFile(file, ROOT);
    assert.deepEqual(errors, [], `${path.relative(ROOT, file)}: ${JSON.stringify(errors)}`);
    const text = fs.readFileSync(file, "utf8");
    for (const m of text.matchAll(/\.kiro\/hooks\/scripts\/[A-Za-z0-9_./-]+\.js/g)) {
      assert.ok(fs.existsSync(path.join(ROOT, m[0])), `${m[0]} does not exist`);
    }
  });
});
