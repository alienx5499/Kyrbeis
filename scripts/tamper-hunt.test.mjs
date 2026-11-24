// Static checks for the K4 tamper-hunt (task 8.1). No Docker, no database.
// Written before the recipe, the agent text and the scripts exist (task 8.2).
//
// Contract assumed for scripts/tamper-hunt/last-run.mjs (design K4):
//   export renderLastRun(evidence) -> markdown string with one table row per attack
//   export writeLastRun(evidenceFile, outFile) -> writes the markdown, or throws
//   evidence shape: { attacks: [{ attack, reported, detected }] }
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { findSecrets, formatFindings, walk } from "./support/scan.mjs";
import {
  AGENT_REL,
  assertAttackOrder,
  byId,
  nodes,
  RECIPE_REL,
  ROOT,
  RUN_DIR_REL,
  read,
  recipe,
  stepNodes,
} from "./support/tamper-hunt.mjs";

const EVIDENCE_PATH = `${RUN_DIR_REL}/evidence.json`;

test("recipe parses and has the top-level fields", () => {
  const r = recipe();
  for (const key of ["name", "inputs", "modelId", "effortLevel", "steps"]) {
    assert.ok(key in r, `recipe has no "${key}" field`);
  }
  assert.ok(Array.isArray(r.steps) && r.steps.length > 0, "recipe has no steps");
});

test("node ids are unique", () => {
  const ids = nodes(recipe().steps).map((n) => n.id);
  assert.equal(new Set(ids).size, ids.length, "duplicate node id in recipe");
});

test("preflight step uses the Tamperer on the cheap model", () => {
  const s = byId("preflight");
  assert.equal(s.agent, "Tamperer");
  assert.equal(s.modelId, "claude-haiku-4.5");
  assert.equal(s.effortLevel, "low");
});

test("attack-loop is a capped repeat that stops on all_detected", () => {
  const loop = byId("attack-loop");
  assert.equal(loop.type, "repeat");
  assert.equal(loop.maxIterations, 3);
  assert.equal(loop.onMaxIterations, "abort");
  const check = loop.stopCondition?.fileCheck;
  assert.ok(check, "attack-loop has no stopCondition.fileCheck");
  assert.ok(JSON.stringify(check).includes("status.json"), "fileCheck does not read status.json");
  assert.ok(
    JSON.stringify(check).includes("$.all_detected"),
    "fileCheck does not test $.all_detected",
  );
  const attack = nodes(loop.steps).find((n) => n.id === "attack");
  assert.ok(attack, "attack step is not inside attack-loop");
  assert.equal(attack.agent, "Tamperer");
  assert.equal(attack.modelId, "claude-sonnet-4.6");
  assert.equal(attack.effortLevel, "medium");
});

test("judge is a parallel allSettled node with exactly the Auditor and Reviewer branches", () => {
  const judge = byId("judge");
  assert.equal(judge.type, "parallel");
  assert.equal(judge.joinPolicy, "allSettled");
  const branches = (judge.branches ?? judge.steps ?? []).map((b) => b.id);
  assert.deepEqual(branches.sort(), ["auditor-verify", "reviewer-compare"]);
  const auditor = byId("auditor-verify");
  assert.equal(auditor.agent, "Auditor");
  assert.equal(auditor.modelId, "claude-sonnet-4.6");
  assert.equal(auditor.effortLevel, "low");
  const reviewer = byId("reviewer-compare");
  assert.equal(reviewer.agent, "Reviewer");
  assert.equal(reviewer.modelId, "claude-opus-4.6");
  assert.equal(reviewer.effortLevel, "high");
});

test("the five attacks appear in K4.2 order in the recipe and in tamperer.md", () => {
  assertAttackOrder(read(RECIPE_REL), RECIPE_REL);
  assertAttackOrder(read(AGENT_REL), AGENT_REL);
});

test("no verification binary is ever run, and verify goes through the API or MCP", () => {
  for (const rel of [RECIPE_REL, AGENT_REL]) {
    assert.ok(
      !/cargo run[^\n]*kyrbeis-verification/.test(read(rel)),
      `${rel} runs the verification binary`,
    );
  }
  const agent = read(AGENT_REL);
  assert.ok(
    /curl[^\n]*\/ledgers\/[^\n]*\/verify/.test(agent),
    `${AGENT_REL} does not call GET /ledgers/<id>/verify by curl`,
  );
  assert.ok(agent.includes("KYRBEIS_API_URL"), `${AGENT_REL} does not read KYRBEIS_API_URL`);
  assert.ok(agent.includes("KYRBEIS_API_TOKEN"), `${AGENT_REL} does not read KYRBEIS_API_TOKEN`);
  assert.ok(
    agent.includes("$TAMPER_DATABASE_URL"),
    `${AGENT_REL} lost the literal $TAMPER_DATABASE_URL`,
  );
});

test("every step has modelId, effortLevel and one reasoning line", () => {
  const steps = stepNodes();
  assert.ok(steps.length >= 4, "recipe has fewer than four agent steps");
  for (const s of steps) {
    assert.ok(s.modelId, `step ${s.id} has no modelId`);
    assert.ok(s.effortLevel, `step ${s.id} has no effortLevel`);
    const lines = String(s.prompt)
      .split("\n")
      .filter((l) => /^Why this model:/.test(l));
    assert.equal(
      lines.length,
      1,
      `step ${s.id} needs exactly one "Why this model:" line in its prompt`,
    );
  }
});

test("the Reviewer step says it has no MCP access", () => {
  const prompt = String(byId("reviewer-compare").prompt);
  assert.ok(
    /no MCP access/i.test(prompt),
    "reviewer-compare prompt has no line saying the Reviewer has no MCP access",
  );
});

test("evidence passes only through declared artifacts", () => {
  const attack = byId("attack");
  // Kiro docs (Author workflows): `artifacts` is a map of logical name to file path.
  const artifacts = attack.artifacts;
  assert.ok(
    artifacts && typeof artifacts === "object" && !Array.isArray(artifacts),
    "artifacts must be a map of name to path, not an array",
  );
  assert.equal(
    artifacts.evidence,
    EVIDENCE_PATH,
    "attack step does not declare the evidence artifact",
  );
  assert.equal(
    artifacts.status,
    `${RUN_DIR_REL}/status.json`,
    "attack step does not declare the status artifact",
  );
  const prompt = String(byId("reviewer-compare").prompt);
  assert.ok(
    prompt.includes("{{artifacts.evidence}}") || prompt.includes(EVIDENCE_PATH),
    "reviewer-compare reads evidence neither by {{artifacts.evidence}} nor by the literal path",
  );
  assert.ok(
    !/<<|evidence\s*:\s*\{/.test(JSON.stringify(recipe().inputs ?? {})),
    "evidence is passed through inputs",
  );
});

test("recipe and agent text hold no secret, connection string or outside path", () => {
  for (const rel of [RECIPE_REL, AGENT_REL]) {
    const found = findSecrets(read(rel));
    assert.deepEqual(found, [], formatFindings(rel, found));
  }
});

test(".gitignore lists status.json and evidence.json of the run folder", () => {
  const lines = read(".gitignore")
    .split(/\r?\n/)
    .map((l) => l.trim());
  for (const name of ["status.json", "evidence.json"]) {
    assert.ok(
      lines.includes(`${RUN_DIR_REL}/${name}`),
      `.gitignore has no line ${RUN_DIR_REL}/${name}`,
    );
  }
});

test("no tamper-hunt file holds a secret", () => {
  for (const dir of ["scripts/tamper-hunt", RUN_DIR_REL]) {
    const abs = path.join(ROOT, dir);
    assert.ok(fs.existsSync(abs), `missing folder: ${dir}`);
    for (const file of walk(abs)) {
      const found = findSecrets(fs.readFileSync(file, "utf8"));
      assert.deepEqual(found, [], formatFindings(path.relative(ROOT, file), found));
    }
  }
});

test("the ledger id is a declared input and every step that calls verify names it", () => {
  assert.ok(
    Object.hasOwn(recipe().inputs ?? {}, "ledger"),
    "inputs must declare ledger, or no agent knows which ledger to verify",
  );
  for (const id of ["preflight", "attack", "auditor-verify"]) {
    assert.ok(
      String(byId(id).prompt).includes("{{ledger}}"),
      `step ${id} calls verify but never names the ledger`,
    );
  }
});
