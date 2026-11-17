// K4.12, K4.13: turn evidence.json into last-run.md, five rows, no secret.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { findSecrets } from "../support/scan.mjs";

const ATTACKS = [
  "edit a row",
  "delete a row",
  "reorder two rows",
  "insert a fake revision",
  "change a digest",
];

const cell = (text) => String(text).replace(/\|/g, "/").replace(/\s+/g, " ").trim();

export function renderLastRun(evidence) {
  const list = evidence?.attacks;
  if (!Array.isArray(list) || list.length !== ATTACKS.length) {
    throw new Error("evidence must hold exactly five attacks");
  }
  const rows = ATTACKS.map((name, i) => {
    const item = list[i];
    if (!item || cell(item.attack).toLowerCase() !== name) {
      throw new Error(`attack ${i + 1} must be "${name}"`);
    }
    return `| ${name} | ${cell(item.reported)} | ${item.detected === true ? "pass" : "fail"} |`;
  });
  return [
    "# Last tamper-hunt run",
    "",
    "| Attack | What verification reported | Result |",
    "| --- | --- | --- |",
    ...rows,
    "",
  ].join("\n");
}

export function writeLastRun(evidenceFile, outFile) {
  const text = renderLastRun(JSON.parse(fs.readFileSync(evidenceFile, "utf8")));
  const found = findSecrets(text);
  if (found.length > 0) {
    const kinds = [...new Set(found.map((f) => f.kind))].join(", ");
    throw new Error(
      `last-run refused: evidence holds ${kinds} (a connection string or outside path)`,
    );
  }
  fs.writeFileSync(outFile, text);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const dir = path.resolve(import.meta.dirname, "../../.kiro/workflows/tamper-hunt");
  writeLastRun(path.join(dir, "evidence.json"), path.join(dir, "last-run.md"));
  console.log("wrote .kiro/workflows/tamper-hunt/last-run.md");
}
