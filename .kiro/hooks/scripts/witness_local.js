#!/usr/bin/env node
// PostToolUse hook — Witness Local
//
// Appends one JSON line to witness.local.jsonl at the repo root.
//
// Fields (in order): tool, path?, input_sha256, output_sha256, at
//   path          — repo-relative, or "[redacted]" for a secret path; absent
//                   when no recognised path field exists in tool_input
//   path_state    — "outside_repo" (instead of path) for a path outside the repo
//   input_sha256  — SHA-256 of stableJson(tool_input)
//   output_sha256 — SHA-256 of stableJson(tool_response)
//   at            — UTC RFC 3339 with seconds, e.g. 2026-10-31T10:00:00Z
//
// stableJson sorts object keys at every level, including nested objects and
// objects inside arrays, so the same logical value always hashes identically
// regardless of key insertion order.

const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const { isSecretName } = require("./secret_names.js");

const PATH_KEYS = ["path", "file_path", "targetFile", "sourcePath", "destinationPath"];

// The secret-name rule is shared with block_dangerous_writes.js.
const isSecretPath = (p) => isSecretName(path.basename(p));

function repoRoot(event) {
  const cwd = typeof event.cwd === "string" ? event.cwd : "";
  return cwd ? path.resolve(cwd) : process.cwd();
}

// Deep-stable JSON: sorts object keys at every level (including inside arrays).
function stableJson(val) {
  if (val === null || typeof val !== "object") return JSON.stringify(val);
  if (Array.isArray(val)) {
    return `[${val.map(stableJson).join(",")}]`;
  }
  const keys = Object.keys(val).sort();
  const pairs = keys.map((k) => `${JSON.stringify(k)}:${stableJson(val[k])}`);
  return `{${pairs.join(",")}}`;
}

function sha256(val) {
  return crypto.createHash("sha256").update(stableJson(val), "utf8").digest("hex");
}

const OUTSIDE = Symbol("outside_repo");

function resolvePath(rawP, root) {
  if (!rawP) return null;
  if (rawP.includes("\\")) return "[redacted]"; // same rule as the Rust reader
  const abs = path.isAbsolute(rawP) ? rawP : path.resolve(root, rawP);
  const rel = path.relative(root, abs);
  if (rel === ".." || rel.startsWith(`..${path.sep}`) || path.isAbsolute(rel)) {
    // a secret name still wins; otherwise keep only the state, never the raw path
    return isSecretPath(abs) ? "[redacted]" : OUTSIDE;
  }
  if (isSecretPath(rel)) return "[redacted]";
  const where = realpathRule(abs, root);
  if (where === "outside") return OUTSIDE; // D3: a symlink out of the repo is outside_repo
  return where === "inside" ? rel : "[redacted]";
}

// Symlink rule: resolve the path (or its nearest existing parent) and require
// the real location to stay inside the real repo root and not be a secret.
// Returns "inside", "outside" or "redacted". Only lstat/realpath are used; the
// target is never read.
function realpathRule(abs, root) {
  const realRoot = fs.realpathSync(root);
  let probe = abs;
  let tail = "";
  while (!fs.existsSync(probe) && !isLink(probe)) {
    const parent = path.dirname(probe);
    if (parent === probe) return "redacted";
    tail = path.join(path.basename(probe), tail);
    probe = parent;
  }
  const real = path.join(fs.realpathSync(probe), tail);
  const rel = path.relative(realRoot, real);
  if (rel === ".." || rel.startsWith(`..${path.sep}`) || path.isAbsolute(rel)) return "outside";
  return isSecretPath(rel) ? "redacted" : "inside";
}

function isLink(p) {
  try {
    return fs.lstatSync(p).isSymbolicLink();
  } catch {
    return false;
  }
}

function extractPath(toolInput, root) {
  for (const key of PATH_KEYS) {
    const raw = toolInput[key];
    if (raw && typeof raw === "string") return resolvePath(raw, root);
  }
  return undefined; // omit field from log line
}

function utcNow() {
  // ISO 8601 with seconds, no milliseconds, ends in Z.
  return new Date().toISOString().replace(/\.\d{3}Z$/, "Z");
}

function handle(raw) {
  const event = JSON.parse(raw);
  if (!event || typeof event !== "object" || Array.isArray(event)) return;
  if (typeof event.cwd !== "string" || !event.cwd) return; // repo root is event.cwd
  const root = repoRoot(event);
  const toolName =
    typeof event.tool_name === "string" && event.tool_name ? event.tool_name : "unknown";
  const toolInput = event.tool_input || {};
  const toolResponse = event.tool_response || {};

  const record = { tool: toolName };

  let p;
  try {
    p = extractPath(toolInput, root);
  } catch {
    p = "[redacted]";
  }
  if (p === OUTSIDE) record.path_state = "outside_repo";
  else if (p !== undefined) record.path = p;

  record.input_sha256 = sha256(toolInput);
  record.output_sha256 = sha256(toolResponse);
  record.at = utcNow();

  fs.appendFileSync(path.join(root, "witness.local.jsonl"), `${JSON.stringify(record)}\n`, "utf8");
}

let raw = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("error", () => process.exit(0));
process.stdin.on("end", () => {
  try {
    handle(raw);
  } catch {
    /* never block the agent; nothing is logged */
  }
  process.exit(0);
});
