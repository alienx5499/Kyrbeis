// Checks of a Kiro hook file (K1.12, K7.9). Returns [{ file, message }].
import fs from "node:fs";
import path from "node:path";

export const TRIGGERS = [
  "PreToolUse",
  "PostToolUse",
  "SessionStart",
  "Stop",
  "UserPromptSubmit",
  "PreTaskExec",
  "PostTaskExec",
  "PreCompact",
  "PostCompact",
  "PostFileCreate",
  "PostFileSave",
  "PostFileDelete",
];
const SCRIPT_PATH = /\.kiro\/hooks\/scripts\/[A-Za-z0-9_./-]+/g;

// `root` is the workspace root that script paths resolve against.
export function checkHookFile(file, root) {
  const errors = [];
  const add = (message) => errors.push({ file, message });
  let doc;
  try {
    doc = JSON.parse(fs.readFileSync(file, "utf8"));
  } catch (err) {
    add(`not valid JSON: ${err.message}`);
    return errors;
  }
  if (doc?.version !== "v1") add(`version must be "v1"`);
  if (!Array.isArray(doc?.hooks) || doc.hooks.length === 0) {
    add("hooks must be a non-empty array");
    return errors;
  }
  doc.hooks.forEach((hook, i) => {
    const at = `hook ${i + 1}`;
    if (typeof hook?.name !== "string" || hook.name === "") add(`${at}: missing name`);
    if (!TRIGGERS.includes(hook?.trigger)) add(`${at}: unknown trigger ${hook?.trigger}`);
    const type = hook?.action?.type;
    if (type !== "command" && type !== "agent") add(`${at}: bad action.type ${type}`);
    if (type === "command") {
      for (const rel of String(hook.action.command ?? "").match(SCRIPT_PATH) ?? []) {
        if (!fs.existsSync(path.join(root, rel))) add(`${at}: script not found: ${rel}`);
      }
    }
  });
  return errors;
}
