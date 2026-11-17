// Runs `witness replay` from the repo root (cwd) and records failures.
// Log: <WITNESS_REPLAY_LOG_DIR or cwd>/witness.replay.log, one JSON line per failure.
// Never logs stderr text or env values. Always exits 0.

const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

process.on("uncaughtException", () => process.exit(0));

function now() {
  return new Date().toISOString().replace(/\.\d+Z$/, "Z");
}

function record(kind) {
  try {
    const dir = process.env.WITNESS_REPLAY_LOG_DIR || process.cwd();
    fs.appendFileSync(
      path.join(dir, "witness.replay.log"),
      `${JSON.stringify({ kind, at: now() })}\n`,
    );
  } catch {}
}

function attempt(cmd, args) {
  return spawnSync(cmd, args, { cwd: process.cwd(), env: process.env, stdio: "ignore" });
}

function replay() {
  const bin = process.env.WITNESS_BIN;
  if (bin) return attempt(bin, ["replay"]);
  const direct = attempt("witness", ["replay"]);
  if (!(direct.error && direct.error.code === "ENOENT")) return direct;
  return attempt("cargo", ["run", "-q", "-p", "witness", "--", "replay"]);
}

try {
  const res = replay();
  if (res.error) record("spawn_failed");
  else if (res.status !== 0) record("replay_failed");
} catch {
  record("spawn_failed");
}
process.exit(0);
