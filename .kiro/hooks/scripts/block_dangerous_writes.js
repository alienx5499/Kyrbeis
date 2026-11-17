#!/usr/bin/env node
// PreToolUse hook — Block Dangerous Writes
//
// Checks every path field present in tool_input. Fields checked:
//   path, file_path, targetFile, sourcePath, destinationPath
// Blocks (exit 2) if any of them break a rule.
//
// Repo root: taken from event.cwd, falls back to process.cwd().

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const childProcess = require("node:child_process");

const VECTORS_PATH = "skeleton/vectors/vectors.json";
const MIGRATION_PREFIX = "skeleton/crates/kyrbeis-pg/migrations/";

// All path-like field names to inspect.
const PATH_FIELDS = ["path", "file_path", "targetFile", "sourcePath", "destinationPath"];

function repoRoot(event) {
  const cwd = event.cwd || "";
  return cwd ? path.resolve(cwd) : process.cwd();
}

function flagPath(sessionId) {
  return path.join(os.tmpdir(), `kiro_update_vectors_${sessionId}.flag`);
}

function toRel(abs, root) {
  const rel = path.relative(root, abs);
  return rel.startsWith("..") ? abs : rel;
}

function isCommitted(rel, root) {
  try {
    const r = childProcess.spawnSync("git", ["ls-files", "--error-unmatch", rel], {
      cwd: root,
      stdio: "pipe",
    });
    return r.status === 0;
  } catch {
    return false;
  }
}

function checkPath(rawP, root, sessionId) {
  const abs = path.isAbsolute(rawP) ? rawP : path.resolve(root, rawP);
  const rel = toRel(abs, root);
  // Messages show repo-relative paths only; a path outside the repo is never printed.
  const shown = path.isAbsolute(rel) ? "[redacted]" : rel;
  // Rules 1-3 compare in lower case; `shown` keeps the original spelling.
  const base = path.basename(abs).toLowerCase();
  const parts = rel.toLowerCase().split(path.sep);

  // Rule 1: .env files except .env.example
  if (base.startsWith(".env") && base !== ".env.example") {
    return `Rule 1 (env file): ${shown}`;
  }

  // Rule 2: .pem or .key
  if (base.endsWith(".pem") || base.endsWith(".key")) {
    return `Rule 2 (key/cert file): ${shown}`;
  }

  // Rule 3: inside a folder named 'secrets'
  if (parts.includes("secrets")) {
    return `Rule 3 (secrets folder): ${shown}`;
  }

  // Rule 4: vectors.json without the unlock flag
  if (rel === VECTORS_PATH) {
    if (!fs.existsSync(flagPath(sessionId))) {
      return `Rule 4 (vectors file — include 'update vectors' in your message to unlock): ${shown}`;
    }
  }

  // Rule 5: already-committed migration file
  if (rel.startsWith(MIGRATION_PREFIX) && isCommitted(rel, root)) {
    return `Rule 5 (committed migration file): ${shown}`;
  }

  return null;
}

let raw = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("end", () => {
  let event;
  try {
    event = JSON.parse(raw);
  } catch {
    process.exit(0);
  }

  const root = repoRoot(event);
  const toolInput = event.tool_input || {};
  const sessionId = event.session_id || "unknown";

  // Check every path field that is present.
  for (const field of PATH_FIELDS) {
    const rawP = toolInput[field];
    if (typeof rawP !== "string" || rawP === "") continue;
    const finding = checkPath(rawP, root, sessionId);
    if (finding) {
      process.stderr.write(`Blocked by block-dangerous-writes: ${finding}\n`);
      process.exit(2);
    }
  }
});
