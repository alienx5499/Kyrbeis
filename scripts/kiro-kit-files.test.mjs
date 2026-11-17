// Kit file checks for the kiro-kit feature (K1.1 to K1.10, K1.12, K7.7).
// Split from kiro-kit.test.mjs, which is near the 280 line limit.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { checkHookFile } from "./support/hooks.mjs";
import { findSecrets, formatFindings, lineCount, walk } from "./support/scan.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const KIT = path.join(ROOT, "skeleton", "kiro-kit");
const names = (dir) => fs.readdirSync(path.join(KIT, dir)).sort();
const read = (rel) => fs.readFileSync(path.join(KIT, rel), "utf8");

test("the Kit has exactly README.md, steering, hooks and agents", () => {
  assert.deepEqual(fs.readdirSync(KIT).sort(), ["README.md", "agents", "hooks", "steering"]);
});

test("the Kit steering has exactly four files", () => {
  assert.deepEqual(names("steering"), ["hashing.md", "language.md", "money.md", "structure.md"]);
});

test("hashing.md links the vectors file and the repo hashing steering by path", () => {
  const text = read("steering/hashing.md");
  for (const target of ["skeleton/vectors/vectors.json", ".kiro/steering/hashing.md"]) {
    assert.ok(text.includes(target), `hashing.md must link ${target}`);
    assert.ok(fs.existsSync(path.join(ROOT, target)), `${target} does not exist`);
  }
});

test("money.md points to the repo money rule and stays at 6 lines or fewer", () => {
  assert.ok(read("steering/money.md").includes(".kiro/steering/money.md"));
  assert.ok(lineCount(path.join(KIT, "steering", "money.md")) <= 6);
});

test("structure.md and language.md are at most 300 lines and name the app layout", () => {
  for (const f of ["structure.md", "language.md"]) {
    assert.ok(lineCount(path.join(KIT, "steering", f)) <= 300, `${f} is over 300 lines`);
  }
  assert.match(read("steering/structure.md"), /apps\/<name>\//);
  assert.match(read("steering/language.md"), /Tamper finding/);
});

test("the Kit has two hook files that run shared scripts and hold no script copy", () => {
  assert.deepEqual(names("hooks"), ["secret-guard.json", "witness.json"]);
  for (const f of names("hooks")) {
    const file = path.join(KIT, "hooks", f);
    assert.deepEqual(checkHookFile(file, ROOT), [], f);
    assert.match(fs.readFileSync(file, "utf8"), /node \.kiro\/hooks\/scripts\/[a-z_]+\.js/);
  }
  const scripts = walk(KIT).filter((p) => /\.(c|m)?js$|\.sh$/.test(p));
  assert.deepEqual(scripts, [], "the Kit must not copy scripts");
});

test("the Kit has one agent, app-builder, with read, write and shell only", () => {
  assert.deepEqual(names("agents"), ["app-builder.md"]);
  const text = read("agents/app-builder.md");
  assert.match(text, /^name: app-builder$/m);
  const front = text.split("---")[1];
  const tools = [...front.matchAll(/^ {2}- (read|write|shell)$/gm)].map((m) => m[1]);
  assert.deepEqual(tools, ["read", "write", "shell"]);
  assert.match(front, /capability: fs_write\n\s+match: \["apps\/<name>\/\*\*"\]\n\s+effect: allow/);
  assert.match(
    front,
    /capability: fs_write\n\s+match: \["\*\*"\]\n(\s+exclude:.*\n)?\s+effect: deny/,
  );
  const resources = [
    ...front.matchAll(/^ {2}- file:\/\/apps\/<name>\/\.kiro\/steering\/(\w+)\.md$/gm),
  ];
  assert.deepEqual(resources.map((m) => m[1]).sort(), [
    "hashing",
    "language",
    "money",
    "structure",
  ]);
});

test("the README is at most 40 lines, says repo root, and names the Context7 privacy line", () => {
  assert.ok(lineCount(path.join(KIT, "README.md")) <= 40);
  const text = read("README.md");
  assert.match(text, /repo(sitory)? root/i);
  assert.match(text, /Context7 sends library names and queries to a third-party service/);
});

test("no Kit file holds a secret, email, database URL or outside path", () => {
  for (const file of walk(KIT)) {
    const found = findSecrets(fs.readFileSync(file, "utf8"));
    assert.deepEqual(found, [], formatFindings(path.relative(ROOT, file), found));
  }
});

test("no Kit file uses an em dash and none is over 280 lines", () => {
  for (const file of walk(KIT)) {
    assert.ok(!fs.readFileSync(file, "utf8").includes("\u2014"), `${file} has an em dash`);
    assert.ok(lineCount(file) <= 300, `${file} is too long`);
  }
});
