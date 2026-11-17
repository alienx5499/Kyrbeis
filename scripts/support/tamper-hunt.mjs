// Helpers for scripts/tamper-hunt.test.mjs: file reads and the recipe tree.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

export const ROOT = path.resolve(import.meta.dirname, "../..");
export const RECIPE_REL = ".kiro/workflows/tamper-hunt.workflow.json";
export const AGENT_REL = ".kiro/agents/tamperer.md";
export const RUN_DIR_REL = ".kiro/workflows/tamper-hunt";
export const ATTACKS = [
  "edit a row",
  "delete a row",
  "reorder two rows",
  "insert a fake revision",
  "change a digest",
];

// Reads a repo file; a missing file fails with its path.
export function read(rel) {
  const file = path.join(ROOT, rel);
  assert.ok(fs.existsSync(file), `missing file: ${rel}`);
  return fs.readFileSync(file, "utf8");
}

export function recipe() {
  const text = read(RECIPE_REL);
  try {
    return JSON.parse(text);
  } catch (e) {
    assert.fail(`${RECIPE_REL} is not valid JSON: ${e.message}`);
  }
}

// Every node of the recipe tree, depth first. Children sit in `steps` or `branches`.
export function nodes(list, out = []) {
  for (const node of list ?? []) {
    out.push(node);
    nodes(node.steps, out);
    nodes(node.branches, out);
  }
  return out;
}

export function byId(id) {
  const found = nodes(recipe().steps).find((n) => n.id === id);
  assert.ok(found, `recipe has no node with id ${id}`);
  return found;
}

export function stepNodes() {
  return nodes(recipe().steps).filter((n) => n.agent !== undefined);
}

// Each attack name must appear in the text, in K4.2 order (case-insensitive).
export function assertAttackOrder(text, label) {
  const lower = text.toLowerCase();
  let last = -1;
  for (const name of ATTACKS) {
    const at = lower.indexOf(name);
    assert.ok(at >= 0, `${label} does not name the attack "${name}"`);
    assert.ok(at > last, `${label} names "${name}" out of order`);
    last = at;
  }
}
