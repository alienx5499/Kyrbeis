#!/usr/bin/env node
// PostToolUse hook — Witness Local
//
// Appends one JSON line to witness.local.jsonl at the repo root.
//
// Fields (in order): tool, path?, input_sha256, output_sha256, at
//   path          — repo-relative, "[redacted]" for secret/outside-repo, absent
//                   when no recognised path field exists in tool_input
//   input_sha256  — SHA-256 of stableJson(tool_input)
//   output_sha256 — SHA-256 of stableJson(tool_response)
//   at            — UTC RFC 3339 with seconds, e.g. 2026-10-31T10:00:00Z
//
// stableJson sorts object keys at every level, including nested objects and
// objects inside arrays, so the same logical value always hashes identically
// regardless of key insertion order.

"use strict";
const crypto = require("crypto");
const fs     = require("fs");
const path   = require("path");

const PATH_KEYS      = ["path", "file_path", "targetFile", "sourcePath", "destinationPath"];
const SECRET_PATH_RE = /(^|[/\\])\.env[^/\\]*$|\.pem$|\.key$/i;

function repoRoot(event) {
  const cwd = event.cwd || "";
  return cwd ? path.resolve(cwd) : process.cwd();
}

// Deep-stable JSON: sorts object keys at every level (including inside arrays).
function stableJson(val) {
  if (val === null || typeof val !== "object") return JSON.stringify(val);
  if (Array.isArray(val)) {
    return "[" + val.map(stableJson).join(",") + "]";
  }
  const keys = Object.keys(val).sort();
  const pairs = keys.map(k => JSON.stringify(k) + ":" + stableJson(val[k]));
  return "{" + pairs.join(",") + "}";
}

function sha256(val) {
  return crypto.createHash("sha256").update(stableJson(val), "utf8").digest("hex");
}

function resolvePath(rawP, root) {
  if (!rawP) return null;
  const abs = path.isAbsolute(rawP) ? rawP : path.resolve(root, rawP);
  const rel = path.relative(root, abs);
  if (rel.startsWith(".."))       return "[redacted]"; // outside repo
  if (SECRET_PATH_RE.test(rel))   return "[redacted]";
  return rel;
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

let raw = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", chunk => { raw += chunk; });
process.stdin.on("end", () => {
  let event;
  try { event = JSON.parse(raw); } catch { process.exit(0); }

  const root         = repoRoot(event);
  const toolName     = event.tool_name     || "unknown";
  const toolInput    = event.tool_input    || {};
  const toolResponse = event.tool_response || {};

  const record = { tool: toolName };

  const p = extractPath(toolInput, root);
  if (p !== undefined) record.path = p;

  record.input_sha256  = sha256(toolInput);
  record.output_sha256 = sha256(toolResponse);
  record.at            = utcNow();

  const witnessFile = path.join(root, "witness.local.jsonl");
  fs.appendFileSync(witnessFile, JSON.stringify(record) + "\n", "utf8");
});
