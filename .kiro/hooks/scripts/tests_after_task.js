#!/usr/bin/env node
// PostTaskExec hook: after a spec task, run the property tests of each changed crate.
// Reads no stdin. Changed paths come from git: tracked changes plus untracked files.
const { spawnSync } = require("node:child_process");

const CRATE_PATH = /^(?:skeleton\/crates|apps\/[^/]+\/crates)\/([^/]+)\/.+/;

// Distinct crate names, in first-seen order, for repo-relative paths.
function mapCrates(paths) {
  const seen = new Set();
  for (const p of paths) {
    const m = CRATE_PATH.exec(p);
    if (m) seen.add(m[1]);
  }
  return [...seen];
}

function gitLines(args) {
  const r = spawnSync("git", args, { encoding: "utf8" });
  if (r.status !== 0) return [];
  return r.stdout.split("\n").filter(Boolean);
}

function changedPaths() {
  return [
    ...gitLines(["diff", "--name-only", "HEAD"]),
    ...gitLines(["ls-files", "--others", "--exclude-standard"]),
  ];
}

function main() {
  const crates = mapCrates(changedPaths());
  if (crates.length === 0) {
    console.log("no crate changed");
    return 0;
  }
  let failed = false;
  for (const crate of crates) {
    const r = spawnSync("cargo", ["test", "-p", crate, "properties"], {
      encoding: "utf8",
      env: { ...process.env, PROPTEST_CASES: "256" },
    });
    if (r.status !== 0) {
      failed = true;
      console.log(`FAILED: ${crate}`);
      const tail = `${r.stdout || ""}${r.stderr || ""}`.split("\n").slice(-40).join("\n");
      if (tail.trim()) console.log(tail);
    }
  }
  return failed ? 1 : 0;
}

if (require.main !== module) {
  module.exports = { mapCrates };
} else {
  process.exit(main());
}
