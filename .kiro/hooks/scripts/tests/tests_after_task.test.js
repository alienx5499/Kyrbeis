// Tests for tests_after_task.js (K7.1 to K7.4): runs the property tests of each changed crate.
// Run: node --test .kiro/hooks/scripts/tests/tests_after_task.test.js
//
// Script interface under test:
//   - run as a hook: reads `git diff --name-only HEAD` plus untracked files in its cwd,
//     reads no stdin, calls `cargo test -p <crate> properties` once per changed crate with
//     PROPTEST_CASES=256, prints `no crate changed` (exit 0, no cargo call) when none,
//     prints `FAILED: <crate>` and exits 1 when cargo fails.
//   - required as a module: exports `mapCrates(paths)`, the distinct crate names in order.
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync, execFileSync } = require("node:child_process");
const { SCRIPTS, REPO, rmrf } = require("./helpers");

const SCRIPT = path.join(SCRIPTS, "tests_after_task.js");

// Temp git repo plus a `cargo` shim that records arguments and the environment it saw.
function fixture() {
  const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), "tests-after-task-")));
  const bin = path.join(root, "bin");
  const log = path.join(root, "cargo.log");
  fs.mkdirSync(bin);
  fs.writeFileSync(
    path.join(bin, "cargo"),
    [
      "#!/bin/sh",
      'echo "ARGS $*" >> "$SHIM_LOG"',
      'echo "CASES $PROPTEST_CASES" >> "$SHIM_LOG"',
      'exit "$SHIM_EXIT"',
      "",
    ].join("\n"),
    { mode: 0o755 },
  );
  const repo = path.join(root, "repo");
  fs.mkdirSync(repo);
  const git = (...args) =>
    execFileSync("git", ["-C", repo, ...args], {
      encoding: "utf8",
      env: {
        ...process.env,
        GIT_AUTHOR_NAME: "t",
        GIT_AUTHOR_EMAIL: "",
        GIT_COMMITTER_NAME: "t",
        GIT_COMMITTER_EMAIL: "",
      },
    });
  git("init", "-q");
  fs.writeFileSync(path.join(repo, "README.md"), "x\n");
  git("add", "README.md");
  git("-c", "commit.gpgsign=false", "commit", "-q", "-m", "base");
  return { root, repo, log, bin, git };
}

function touch(repo, rel) {
  const file = path.join(repo, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, "// changed\n");
}

function runScript(fx, exit = 0) {
  fs.rmSync(fx.log, { force: true });
  const r = spawnSync(process.execPath, [SCRIPT], {
    cwd: fx.repo,
    encoding: "utf8",
    input: "",
    env: {
      ...process.env,
      PATH: `${fx.bin}${path.delimiter}${process.env.PATH}`,
      SHIM_LOG: fx.log,
      SHIM_EXIT: String(exit),
    },
  });
  const lines = fs.existsSync(fx.log)
    ? fs.readFileSync(fx.log, "utf8").split("\n").filter(Boolean)
    : [];
  return { code: r.status, stdout: r.stdout, stderr: r.stderr, lines };
}

test("changed skeleton and app crate files map to one cargo call per crate", () => {
  const fx = fixture();
  try {
    touch(fx.repo, "skeleton/crates/kyrbeis-hash/src/lib.rs");
    touch(fx.repo, "skeleton/crates/kyrbeis-hash/tests/a.rs");
    touch(fx.repo, "apps/agent-witness/crates/witness/src/main.rs");
    const r = runScript(fx);
    assert.equal(r.code, 0, r.stdout + r.stderr);
    const calls = r.lines.filter((l) => l.startsWith("ARGS "));
    assert.equal(calls.length, 2);
    assert.ok(calls.includes("ARGS test -p kyrbeis-hash properties"));
    assert.ok(calls.includes("ARGS test -p witness properties"));
  } finally {
    rmrf(fx.root);
  }
});

test("a modified tracked file under a crate is mapped like an untracked one", () => {
  const fx = fixture();
  try {
    touch(fx.repo, "skeleton/crates/kyrbeis-ledger/src/lib.rs");
    fx.git("add", ".");
    fx.git("-c", "commit.gpgsign=false", "commit", "-q", "-m", "crate");
    fs.appendFileSync(path.join(fx.repo, "skeleton/crates/kyrbeis-ledger/src/lib.rs"), "// edit\n");
    const r = runScript(fx);
    assert.equal(r.code, 0, r.stdout + r.stderr);
    assert.deepEqual(
      r.lines.filter((l) => l.startsWith("ARGS ")),
      ["ARGS test -p kyrbeis-ledger properties"],
    );
  } finally {
    rmrf(fx.root);
  }
});

test("paths outside crates map to no crate: one line, exit 0, no cargo call", () => {
  const fx = fixture();
  try {
    touch(fx.repo, "docs/note.md");
    touch(fx.repo, "skeleton/packages/hash/src/index.ts");
    touch(fx.repo, "apps/invoice-trail/web/src/page.tsx");
    touch(fx.repo, "skeleton/crates/loose-file.rs");
    const r = runScript(fx);
    assert.equal(r.code, 0);
    assert.equal(r.stdout.trim(), "no crate changed");
    assert.deepEqual(r.lines, []);
  } finally {
    rmrf(fx.root);
  }
});

test("cargo runs with PROPTEST_CASES=256 and the properties filter", () => {
  const fx = fixture();
  try {
    touch(fx.repo, "skeleton/crates/kyrbeis-mirror/src/lib.rs");
    const r = runScript(fx);
    assert.equal(r.code, 0, r.stdout + r.stderr);
    assert.ok(r.lines.includes("CASES 256"), r.lines.join("\n"));
    assert.ok(r.lines.includes("ARGS test -p kyrbeis-mirror properties"));
  } finally {
    rmrf(fx.root);
  }
});

test("a failing cargo prints FAILED: <crate> and exits 1", () => {
  const fx = fixture();
  try {
    touch(fx.repo, "skeleton/crates/kyrbeis-pg/src/lib.rs");
    const r = runScript(fx, 101);
    assert.equal(r.code, 1);
    assert.match(r.stdout, /^FAILED: kyrbeis-pg$/m);
  } finally {
    rmrf(fx.root);
  }
});

test("no with_cases(n) below 256 exists under skeleton/crates and apps", () => {
  const found = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      if (e.name === "target" || e.name === "node_modules" || e.name === ".next") continue;
      const p = path.join(dir, e.name);
      if (e.isDirectory()) walk(p);
      else if (e.name.endsWith(".rs")) {
        fs.readFileSync(p, "utf8")
          .split("\n")
          .forEach((line, i) => {
            for (const m of line.matchAll(/with_cases\(\s*(\d+)\s*\)/g)) {
              if (Number(m[1]) < 256) found.push(`${path.relative(REPO, p)}:${i + 1}`);
            }
          });
      }
    }
  };
  for (const top of ["skeleton/crates", "apps"]) walk(path.join(REPO, top));
  assert.deepEqual(found, []);
});

// Small seeded generator (mulberry32), so a failing case can be replayed from its seed.
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// proves K7.1
// Feature: kiro-kit, Property 7
test("for any path list the mapped crates are exactly the distinct crate names", () => {
  const { mapCrates } = require(SCRIPT);
  const names = ["kyrbeis-hash", "kyrbeis-ledger", "witness", "invoices", "a", "x-y"];
  const roots = (n) => [
    `skeleton/crates/${n}/`,
    `apps/agent-witness/crates/${n}/`,
    `apps/app-${n}/crates/${n}/`,
  ];
  const other = ["docs/", "skeleton/packages/hash/", "apps/x/web/", "crates/", "apps/crates/", ""];
  const tails = ["src/lib.rs", "tests/a.rs", "Cargo.toml", "f"];
  const seed = Number(process.env.SEED) || Date.now() % 1e9;
  const next = rng(seed);
  const pick = (xs) => xs[Math.floor(next() * xs.length)];
  for (let i = 0; i < 256; i++) {
    const paths = [];
    const expected = new Set();
    for (let k = Math.floor(next() * 12); k > 0; k--) {
      if (next() < 0.6) {
        const n = pick(names);
        paths.push(pick(roots(n)) + pick(tails));
        expected.add(n);
      } else {
        paths.push(pick(other) + pick(tails));
      }
    }
    const got = mapCrates(paths);
    assert.deepEqual(
      [...got].sort(),
      [...expected].sort(),
      `seed ${seed} case ${i}: ${JSON.stringify(paths)}`,
    );
    assert.equal(new Set(got).size, got.length, `seed ${seed} case ${i}: duplicates`);
  }
});
