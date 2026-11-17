// Checks for the two project skills (K6.1 to K6.6). Written before the skills exist (task 5.1).
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { parseFrontMatter } from "./support/frontmatter.mjs";
import { lineCount } from "./support/scan.mjs";
import { sharedRun } from "./support/words.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const HASHING = ".kiro/steering/hashing.md";
const SKILLS = ["rfc6962-proofs", "opentimestamps"];
const skillPath = (name) => `.kiro/skills/${name}/SKILL.md`;
const abs = (rel) => path.join(ROOT, rel);

// Reads a skill; a missing file fails with a message naming the path.
function load(name) {
  const rel = skillPath(name);
  assert.ok(fs.existsSync(abs(rel)), `missing file: ${rel}`);
  const text = fs.readFileSync(abs(rel), "utf8");
  const parsed = parseFrontMatter(text);
  assert.ok(parsed, `${rel} has no front matter`);
  return { rel, text, ...parsed };
}

// Repo paths named in backticks or link targets, skipping globs and placeholders.
function referencedPaths(text) {
  const found = new Set();
  const re = /(?:`|\()((?:skeleton|\.kiro|apps|docs)\/[^`)\s#]+)/g;
  for (const m of text.matchAll(re)) {
    const p = m[1].replace(/[.,;:]+$/, "");
    if (!/[*<>{}]/.test(p)) found.add(p);
  }
  return [...found];
}

for (const name of SKILLS) {
  test(`${name}: file exists and has at most 300 lines`, () => {
    const { rel } = load(name);
    assert.ok(lineCount(abs(rel)) <= 300, `${rel} is over 300 lines`);
  });

  test(`${name}: front matter name equals the folder`, () => {
    const { rel, data } = load(name);
    assert.equal(data.name, name, `${rel} name must equal the folder`);
  });

  test(`${name}: description is 1 to 500 characters with a concrete trigger`, () => {
    const { rel, data } = load(name);
    const d = data.description ?? "";
    assert.ok(d.length >= 1 && d.length <= 500, `${rel} description length ${d.length}`);
    assert.match(d, /\b(use when|when)\b/i, `${rel} description needs a "when" trigger`);
  });

  test(`${name}: links the hashing steering and copies none of its words`, () => {
    const { rel, body } = load(name);
    assert.ok(fs.existsSync(abs(HASHING)), `missing path: ${HASHING}`);
    assert.ok(body.includes(HASHING), `${rel} must link ${HASHING}`);
    const run = sharedRun(body, fs.readFileSync(abs(HASHING), "utf8"), 10);
    assert.equal(run, null, `${rel} shares a 10 word run with ${HASHING}: "${run}"`);
  });

  test(`${name}: every referenced repo path exists`, () => {
    const { rel, text } = load(name);
    const missing = referencedPaths(text).filter((p) => !fs.existsSync(abs(p)));
    assert.deepEqual(missing, [], `${rel} names missing path(s): ${missing.join(", ")}`);
  });
}

test("rfc6962-proofs names the vectors file and the vectors file exists", () => {
  const vectors = "skeleton/vectors/vectors.json";
  assert.ok(fs.existsSync(abs(vectors)), `missing path: ${vectors}`);
  const { rel, body } = load("rfc6962-proofs");
  assert.ok(body.includes(vectors), `${rel} must name ${vectors}`);
});

test("rfc6962-proofs explains inclusion and consistency proofs", () => {
  const { rel, body } = load("rfc6962-proofs");
  assert.match(body, /inclusion proof/i, `${rel} must explain inclusion proofs`);
  assert.match(body, /consistency proof/i, `${rel} must explain consistency proofs`);
});

test("opentimestamps lists the lifecycle in order", () => {
  const { rel, body } = load("opentimestamps");
  const lower = body.toLowerCase();
  const at = ["submitted", "pending", "confirmed"].map((w) => lower.indexOf(w));
  assert.ok(
    at.every((i) => i >= 0),
    `${rel} must name submitted, pending and confirmed`,
  );
  assert.ok(
    at[0] < at[1] && at[1] < at[2],
    `${rel} lifecycle order is not submitted, pending, confirmed`,
  );
  assert.match(body, /anchor height/i, `${rel} must say confirmed at an anchor height`);
});

test("opentimestamps explains the pending and confirmed badges", () => {
  const { rel, body } = load("opentimestamps");
  assert.match(body, /badge/i, `${rel} must explain badges`);
  assert.match(
    body,
    /pending[^\n]*badge|badge[^\n]*pending/i,
    `${rel} must explain the pending badge`,
  );
  assert.match(
    body,
    /confirmed[^\n]*badge|badge[^\n]*confirmed/i,
    `${rel} must explain the confirmed badge`,
  );
});

test("opentimestamps has no ghost, no bare height, no prevents or immutable claim", () => {
  const { rel, body } = load("opentimestamps");
  assert.doesNotMatch(body, /ghost/i, `${rel} must not use "ghost"`);
  assert.doesNotMatch(
    body,
    /(?<!anchor |ledger )\bheight\b/i,
    `${rel} uses "height" without anchor or ledger`,
  );
  assert.doesNotMatch(
    body,
    /\bprevents?\b|\bimmutable\b/i,
    `${rel} must not claim prevention or immutability`,
  );
});
