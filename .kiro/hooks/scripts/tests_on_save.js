#!/usr/bin/env node
// PostFileSave hook — Tests on Save
//
// Triggered when any .rs file under skeleton/crates/ is saved.
// Runs `cargo test --workspace --quiet` and `cargo clippy --workspace --quiet`
// from the Cargo workspace root, then prints only failure and compile-error
// lines. Stays silent if no Cargo workspace exists yet.
//
// Cargo root: looks for Cargo.toml at repo root first, then skeleton/.
// Repo root: taken from event.cwd, falls back to process.cwd().

const childProcess = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");

const FAILURE_RE = /FAILED|^error(?:\[E\d+\])?:|panicked at|test result:.*failed [^0]/m;

function repoRoot(event) {
  const cwd = event.cwd || "";
  return cwd ? path.resolve(cwd) : process.cwd();
}

function cargoRoot(root) {
  if (fs.existsSync(path.join(root, "Cargo.toml"))) return root;
  if (fs.existsSync(path.join(root, "skeleton", "Cargo.toml"))) return path.join(root, "skeleton");
  return null; // no workspace yet
}

function runQuiet(cmd, args, cwd) {
  const r = childProcess.spawnSync(cmd, args, {
    cwd,
    stdio: "pipe",
    encoding: "utf8",
  });
  return (r.stdout || "") + (r.stderr || "");
}

function filterFailures(output) {
  return output
    .split("\n")
    .filter((line) => FAILURE_RE.test(line))
    .join("\n")
    .trim();
}

let raw = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("end", () => {
  let event = {};
  try {
    event = JSON.parse(raw);
  } catch {
    /* PostFileSave may send no JSON */
  }

  const root = repoRoot(event);
  const cargo = cargoRoot(root);
  if (!cargo) process.exit(0); // no workspace yet — stay silent

  const testOut = runQuiet("cargo", ["test", "--workspace", "--quiet"], cargo);
  const clippyOut = runQuiet(
    "cargo",
    ["clippy", "--workspace", "--quiet", "--", "-D", "warnings"],
    cargo,
  );

  const failures = filterFailures(`${testOut}\n${clippyOut}`);
  if (failures) process.stdout.write(`${failures}\n`);
});
