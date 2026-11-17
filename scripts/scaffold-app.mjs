// Scaffolds a new app from the templates and the Kit: node scripts/scaffold-app.mjs <name>
// Run from the workspace root. Every check runs before the first write (K2.4 to K2.9).
import path from "node:path";
import { fileURLToPath } from "node:url";
import { applyPlan } from "./scaffold/apply.mjs";
import { buildPlan } from "./scaffold/plan.mjs";
import { checkAll } from "./scaffold/validate.mjs";

const TEMPLATES = path.join(path.dirname(fileURLToPath(import.meta.url)), "scaffold", "templates");

const fail = (message) => {
  console.error(`scaffold-app: ${message}`);
  process.exitCode = 1;
};

function nextSteps(name) {
  return [
    `Created apps/${name}. Next steps:`,
    `  1. cargo check -p ${name}`,
    "  2. pnpm install",
    `  3. pnpm -C apps/${name}/web typecheck`,
    `  4. Read apps/${name}/.kiro-kit/README.md to add the steering, hooks and agent.`,
  ].join("\n");
}

function main() {
  const root = process.cwd();
  const name = process.argv[2] ?? "";
  const checked = checkAll(root, name);
  if (!checked.ok) return fail(checked.message);
  const plan = buildPlan({ root, name, templatesDir: TEMPLATES });
  applyPlan({ root, name, plan });
  console.log(nextSteps(name));
}

try {
  main();
} catch (err) {
  fail(err instanceof Error ? err.message : String(err));
}
