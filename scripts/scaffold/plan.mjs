// Builds the whole plan in memory: files from the templates and the Kit, plus the two workspace
// edits. Touches no disk except to read (K2.4, K2.5, K2.6, K2.7).
import fs from "node:fs";
import path from "node:path";
import { addMember, addPackage } from "./workspace.mjs";

const TOKEN = /\{\{(name|Name|snake|NAME_UPPER)\}\}/g;

// `{{name}}` kebab, `{{snake}}` for Rust identifiers, `{{Name}}` for titles, `{{NAME_UPPER}}` for env vars.
export function names(name) {
  const words = name.split("-");
  return {
    name,
    snake: words.join("_"),
    Name: words.map((w) => w[0].toUpperCase() + w.slice(1)).join(" "),
    NAME_UPPER: words.join("_").toUpperCase(),
  };
}

const fill = (text, values) => text.replace(TOKEN, (_, key) => values[key]);

function walk(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, e.name);
    if (e.isSymbolicLink()) throw new Error(`symlink in ${full}: copy refused`);
    if (e.isDirectory()) out.push(...walk(full).map((f) => `${e.name}/${f}`));
    else out.push(e.name);
  }
  return out.sort();
}

// templates/crate/** goes to crates/<name>/**; templates/web/** goes to web/**.
function templateFiles(templatesDir, values) {
  const files = [];
  for (const rel of walk(templatesDir)) {
    if (!rel.endsWith(".tmpl")) throw new Error(`template without .tmpl suffix: ${rel}`);
    const [top, ...rest] = rel.slice(0, -".tmpl".length).split("/");
    const base = top === "crate" ? `crates/${values.name}` : top;
    const text = fs.readFileSync(path.join(templatesDir, rel), "utf8");
    files.push({ path: [base, ...rest].join("/"), bytes: Buffer.from(fill(text, values)) });
  }
  return files;
}

// The Kit is copied byte for byte into .kiro-kit/ (no substitution).
function kitFiles(kitDir) {
  if (!fs.existsSync(kitDir)) throw new Error("Kit missing: skeleton/kiro-kit not found");
  return walk(kitDir).map((rel) => ({
    path: `.kiro-kit/${rel}`,
    bytes: fs.readFileSync(path.join(kitDir, rel)),
  }));
}

// Returns `{ files, edits }`; file paths are relative to apps/<name>/.
export function buildPlan({ root, name, templatesDir }) {
  const values = names(name);
  const files = [
    ...templateFiles(templatesDir, values),
    ...kitFiles(path.join(root, "skeleton", "kiro-kit")),
  ];
  const edit = (file, change) => {
    const before = fs.readFileSync(path.join(root, file), "utf8");
    return { file, before, after: change(before, name) };
  };
  return {
    files,
    edits: [edit("Cargo.toml", addMember), edit("pnpm-workspace.yaml", addPackage)],
  };
}
