// Shared helpers for the scaffold tests: temp workspace, tree hash, runner, seeded cases.
import { spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
export const SCRIPT = path.join(ROOT, "scripts", "scaffold-app.mjs");
export const VALIDATE = path.join(ROOT, "scripts", "scaffold", "validate.mjs");
export const CASES = 256;
const REGRESSIONS = path.join(ROOT, "scripts", "regressions", "scaffold-app.txt");

const SKIP = new Set(["target", "node_modules", ".next", ".git"]);
const keep = (src) => !SKIP.has(path.basename(src));

// Makes os.tmpdir()/kyrbeis-scaffold-<random> with the workspace files the script needs.
// `full` also copies skeleton/crates, skeleton/test-support and skeleton/vectors (only the compile test needs them).
export function makeWorkspace({ app, full = false } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "kyrbeis-scaffold-"));
  for (const f of ["Cargo.toml", "Cargo.lock", "pnpm-workspace.yaml"])
    fs.copyFileSync(path.join(ROOT, f), path.join(dir, f));
  // kyrbeis-api has a path dev-dependency on the invoices crate (task 2.3, K3), so cargo needs it.
  const parts = [
    "skeleton/kiro-kit",
    ...(full
      ? [
          "skeleton/crates",
          "skeleton/test-support",
          "skeleton/vectors",
          "apps/invoice-trail/crates/invoices",
        ]
      : []),
  ];
  for (const p of parts)
    fs.cpSync(path.join(ROOT, p), path.join(dir, p), { recursive: true, filter: keep });
  fs.mkdirSync(path.join(dir, "apps"), { recursive: true });
  if (app) {
    fs.mkdirSync(path.join(dir, "apps", app), { recursive: true });
    fs.writeFileSync(path.join(dir, "apps", app, "APP.md"), `# ${app}\n`);
  }
  return dir;
}

export const removeWorkspace = (dir) => fs.rmSync(dir, { recursive: true, force: true });

// Hash of every path under `dir`: relative name, type, file bytes or link target.
export function treeHash(dir) {
  const h = crypto.createHash("sha256");
  const walk = (cur) => {
    for (const name of fs.readdirSync(cur).sort()) {
      const full = path.join(cur, name);
      const rel = path.relative(dir, full);
      const st = fs.lstatSync(full);
      if (st.isSymbolicLink()) h.update(`L ${rel} ${fs.readlinkSync(full)}\n`);
      else if (st.isDirectory()) {
        h.update(`D ${rel}\n`);
        walk(full);
      } else h.update(`F ${rel} `).update(fs.readFileSync(full)).update("\n");
    }
  };
  walk(dir);
  return h.digest("hex");
}

// Runs the scaffold script with the temp workspace as the working directory.
export function runScaffold(dir, name) {
  return spawnSync(process.execPath, [SCRIPT, name], {
    cwd: dir,
    encoding: "utf8",
    timeout: 60000,
  });
}

export function listFiles(dir) {
  const out = [];
  const walk = (cur) => {
    for (const e of fs.readdirSync(cur, { withFileTypes: true })) {
      const full = path.join(cur, e.name);
      if (e.isDirectory()) walk(full);
      else out.push(path.relative(dir, full).split(path.sep).join("/"));
    }
  };
  if (fs.existsSync(dir)) walk(dir);
  return out.sort();
}

// Small seeded generator (mulberry32). No dependency.
export function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const savedSeeds = () =>
  fs.existsSync(REGRESSIONS)
    ? fs
        .readFileSync(REGRESSIONS, "utf8")
        .split("\n")
        .filter((l) => /^\d+$/.test(l.trim()))
        .map(Number)
    : [];

// Runs prop(rand, i) for CASES cases per seed (saved seeds first). Prints and keeps a failing seed.
export function forAll(prop) {
  const fresh = Number(process.env.SCAFFOLD_SEED ?? Date.now() % 2 ** 31);
  for (const seed of [...savedSeeds(), fresh]) {
    const rand = rng(seed);
    for (let i = 0; i < CASES; i++) {
      try {
        prop(rand, i);
      } catch (err) {
        fs.mkdirSync(path.dirname(REGRESSIONS), { recursive: true });
        if (!savedSeeds().includes(seed)) fs.appendFileSync(REGRESSIONS, `${seed}\n`);
        console.error(`property failed: seed=${seed} case=${i}`);
        throw err;
      }
    }
  }
}

export const pick = (rand, s) => s[Math.floor(rand() * s.length)];
export const between = (rand, lo, hi) => lo + Math.floor(rand() * (hi - lo + 1));

// A valid kebab-case name that is unlikely to clash with anything.
export function validName(rand) {
  const first = pick(rand, "abcdefghijklmnopqrstuvwxyz");
  const rest = Array.from({ length: between(rand, 0, 20) }, () =>
    pick(rand, "abcdefghijklmnopqrstuvwxyz0123456789"),
  );
  return [first, ...rest].join("");
}

// Independent character-by-character rule for K2.9.
export function nameRule(s) {
  if (s.length < 1 || s.length > 64) return false;
  if (!/[a-z]/.test(s[0])) return false;
  let prevHyphen = false;
  for (const ch of s) {
    const hyphen = ch === "-";
    const ok = hyphen || (ch >= "a" && ch <= "z") || (ch >= "0" && ch <= "9");
    if (!ok || (hyphen && prevHyphen)) return false;
    prevHyphen = hyphen;
  }
  return !prevHyphen;
}

export function cargoMemberLines(dir) {
  return fs.readFileSync(path.join(dir, "Cargo.toml"), "utf8").split("\n");
}
export function pnpmLines(dir) {
  return fs.readFileSync(path.join(dir, "pnpm-workspace.yaml"), "utf8").split("\n");
}
