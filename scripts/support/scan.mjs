// Secret and hygiene scans. Findings hold a kind and a line, never the matched text.
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";

const require = createRequire(import.meta.url);
const guardPath = path.resolve(import.meta.dirname, "../../.kiro/hooks/scripts/secret_guard.js");
const { SECRET_PATTERNS } = require(guardPath);

// Same placeholder rule as the hook: $VAR and ${VAR} are removed before scanning.
const PLACEHOLDER_RE = /\$\{?[A-Za-z_][A-Za-z0-9_]*\}?/g;

// Extra patterns of this feature (K1.11, K5.9, K4.13).
const EXTRA_PATTERNS = [
  { label: "email", re: /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}/ },
  { label: "outside path", re: /(?<![A-Za-z0-9_.-])\/(?:Users|home)\/[A-Za-z0-9_.-]+/ },
  { label: "database URL", re: /postgre(?:s|sql):\/\/(?!localhost\b|db\.example\b)[^\s"'`]+/ },
];

// Returns [{ kind, line }] (line is 1-based). A line can report more than one kind.
export function findSecrets(text) {
  const found = [];
  text.split(/\r?\n/).forEach((raw, i) => {
    const line = raw.replace(PLACEHOLDER_RE, "");
    for (const { label, re } of [...SECRET_PATTERNS, ...EXTRA_PATTERNS]) {
      if (re.test(line)) found.push({ kind: label, line: i + 1 });
    }
  });
  return found;
}

// One line per finding: file, line, kind. Never the value.
export function formatFindings(file, findings) {
  return findings.map((f) => `${file}:${f.line} ${f.kind}`).join("\n");
}

// Every file below `dir`, skipping build and vendor folders.
export function walk(dir) {
  const skip = new Set(["node_modules", "target", ".next", ".git"]);
  const out = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (skip.has(entry.name)) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out.push(...walk(full));
    else if (entry.isFile()) out.push(full);
  }
  return out;
}

// Number of lines in a file; a final newline does not add a line.
export function lineCount(file) {
  const text = fs.readFileSync(file, "utf8");
  if (text === "") return 0;
  return text.replace(/\n$/, "").split("\n").length;
}
