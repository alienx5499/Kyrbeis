// Scaffold script tests (K2.6 to K2.12). Written before the script, so they fail until task 4.2.
// Property tests live in scaffold-app.props.test.mjs.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import {
  listFiles,
  makeWorkspace,
  pnpmLines,
  ROOT,
  removeWorkspace,
  runScaffold,
  treeHash,
} from "./support/scaffold-env.mjs";

const SKIP = /(^|\/)(node_modules|\.next|target|\.git)\//;
const NOT_GENERATED = (f) => f === "APP.md" || f.startsWith(".kiro-kit/");

// Runs `body(dir)` in a fresh temp workspace and always removes it.
function inWorkspace(opts, body) {
  const dir = makeWorkspace(opts);
  try {
    return body(dir);
  } finally {
    removeWorkspace(dir);
  }
}

function refusal(dir, name, causeWord) {
  const before = treeHash(dir);
  const res = runScaffold(dir, name);
  assert.notEqual(res.status, 0, `expected a non-zero exit, got ${res.status}\n${res.stderr}`);
  assert.match(`${res.stdout}${res.stderr}`, causeWord, "message must name the cause");
  assert.doesNotMatch(res.stderr, /Cannot find module|MODULE_NOT_FOUND/, "the script must exist");
  assert.doesNotMatch(res.stderr, /\n\s+at /, "no stack trace");
  assert.equal(treeHash(dir), before, "the tree must be unchanged");
}

test("refuses_existing_app_and_writes_nothing", () => {
  inWorkspace({ app: "taken" }, (dir) => {
    fs.writeFileSync(path.join(dir, "apps", "taken", "other.txt"), "x");
    refusal(dir, "taken", /exist/i);
  });
});

test("refuses_bad_name_and_writes_nothing", () => {
  for (const bad of ["Bad", "1abc", "a--b", "trail-", "has space", "a.b", ""]) {
    inWorkspace({}, (dir) => refusal(dir, bad, /name/i));
  }
});

test("refuses_path_escape_and_writes_nothing", () => {
  inWorkspace({}, (dir) => {
    refusal(dir, "../escape", /path|outside|escape/i);
    refusal(dir, "a/../../escape", /path|outside|escape/i);
    refusal(dir, path.join(os.tmpdir(), "kyrbeis-abs"), /path|outside|escape/i);
  });
  inWorkspace({}, (dir) => {
    const outside = fs.mkdtempSync(path.join(os.tmpdir(), "kyrbeis-scaffold-out-"));
    try {
      fs.symlinkSync(outside, path.join(dir, "apps", "linked"));
      refusal(dir, "linked", /path|outside|escape|symlink/i);
      assert.deepEqual(fs.readdirSync(outside), [], "nothing may be written outside apps/");
    } finally {
      removeWorkspace(outside);
    }
  });
});

test("first_run_creates_layout_and_edits_two_workspace_lines", () => {
  inWorkspace({ app: "demo-app" }, (dir) => {
    const cargo = fs.readFileSync(path.join(dir, "Cargo.toml"), "utf8");
    const pnpm = pnpmLines(dir);
    const res = runScaffold(dir, "demo-app");
    assert.equal(res.status, 0, res.stderr);
    assert.match(res.stdout, /next/i, "next steps are printed");
    const files = listFiles(path.join(dir, "apps", "demo-app"));
    for (const f of [
      "crates/demo-app/Cargo.toml",
      "crates/demo-app/src/main.rs",
      "crates/demo-app/tests/main.rs",
      "web/package.json",
      "web/tsconfig.json",
      ".kiro-kit/README.md",
    ])
      assert.ok(files.includes(f), `missing ${f}`);
    const after = fs.readFileSync(path.join(dir, "Cargo.toml"), "utf8");
    assert.equal(after.split("apps/demo-app/crates/*").length - 1, 1);
    assert.equal(after.replace(/,?\s*"apps\/demo-app\/crates\/\*"/, ""), cargo);
    const added = pnpmLines(dir).filter((l) => !pnpm.includes(l));
    assert.equal(added.length, 1);
    assert.match(added[0], /apps\/demo-app\/web/);
    assert.equal(pnpmLines(dir).length, pnpm.length + 1);
  });
});

// Files git ignores (build output, notes `next dev` writes) may exist on disk, so they never
// count as core files; a generated one the template writes on purpose is still allowed.
function gitIgnored(dirRel, files) {
  const r = spawnSync("git", ["check-ignore", "--stdin"], {
    cwd: path.join(ROOT, dirRel),
    input: files.join("\n"),
    encoding: "utf8",
  });
  return new Set(r.stdout.split("\n").filter(Boolean));
}

// The core is the tracked relative paths both reference apps share, with the app name replaced.
function referenceLists() {
  const list = (dirRel, fromName) => {
    const files = listFiles(path.join(ROOT, dirRel))
      .filter((f) => !SKIP.test(`${f}`) && !/(^|\/)(public|tests)\//.test(f))
      .filter((f) => !f.endsWith("tsbuildinfo"))
      // App icons are per-app brand images, like public/; the text templates cannot hold them.
      .filter((f) => !/(^|\/)src\/app\/(favicon\.ico|apple-icon\.png|icon\.png)$/.test(f));
    const ignored = gitIgnored(dirRel, files);
    const named = (f) => f.split(fromName).join("<name>");
    return { all: files.map(named), tracked: files.filter((f) => !ignored.has(f)).map(named) };
  };
  const w = list("apps/agent-witness", "witness");
  const i = list("apps/invoice-trail", "invoices");
  return {
    core: w.tracked.filter((f) => i.tracked.includes(f)),
    union: [...new Set([...w.all, ...i.all])].sort(),
  };
}

test("generated_layout_matches_reference_apps", () => {
  const { core, union } = referenceLists();
  inWorkspace({ app: "demo-app" }, (dir) => {
    const res = runScaffold(dir, "demo-app");
    assert.equal(res.status, 0, res.stderr);
    const generated = listFiles(path.join(dir, "apps", "demo-app"))
      .filter((f) => !NOT_GENERATED(f))
      // The reference lists leave out tests/ and public/; the generated crate has its own tests/.
      .filter((f) => !/(^|\/)(public|tests)\//.test(f))
      .map((f) => f.split("demo-app").join("<name>"));
    console.log(`core list (${core.length}): ${core.join(", ")}`);
    console.log(`generated list (${generated.length}): ${generated.join(", ")}`);
    const missing = core.filter((f) => !generated.includes(f));
    // A file git ignores in the reference apps (next-env.d.ts, which `next dev` writes) is absent
    // from a clean checkout, so it is allowed by name rather than by being on disk.
    const outside = generated.filter((f) => !union.includes(f));
    const ignored = gitIgnored(
      "apps/agent-witness",
      outside.map((f) => f.split("<name>").join("witness")),
    );
    const extra = outside.filter((f) => !ignored.has(f.split("<name>").join("witness")));
    assert.deepEqual(missing, [], "core files missing from the generated app");
    assert.deepEqual(extra, [], "generated files outside the reference union");
  });
});

test("web template has only GET calls and no ledger writes", () => {
  const dir = path.join(ROOT, "scripts", "scaffold", "templates");
  assert.ok(fs.existsSync(dir), `templates folder missing: ${path.relative(ROOT, dir)}`);
  const webFiles = listFiles(dir).filter((f) => /(^|\/)web\//.test(f));
  assert.ok(webFiles.length > 0, "no web template files");
  for (const f of webFiles) {
    const text = fs.readFileSync(path.join(dir, f), "utf8");
    for (const m of text.matchAll(/method\s*:\s*["'`]?(\w+)/gi))
      assert.equal(m[1].toUpperCase(), "GET", `${f} uses method ${m[1]}`);
    assert.doesNotMatch(text, /\b(POST|PUT|PATCH|DELETE)\b/, `${f} must not write`);
  }
});

test("generated_app_compiles", { timeout: 120000 }, () => {
  const name = "demo-app";
  inWorkspace({ app: name, full: true }, (dir) => {
    const res = runScaffold(dir, name);
    assert.equal(res.status, 0, res.stderr);
    // Trim the members to the skeleton crates and the new crate; the rest of Cargo.toml stays.
    const manifest = path.join(dir, "Cargo.toml");
    fs.writeFileSync(
      manifest,
      fs
        .readFileSync(manifest, "utf8")
        .replace(
          /members\s*=\s*\[[^\]]*\]/,
          `members = ["skeleton/crates/*", "apps/${name}/crates/*"]`,
        ),
    );
    const env = { ...process.env, CARGO_TARGET_DIR: path.join(ROOT, "target", "scaffold-check") };
    const cargo = spawnSync("cargo", ["check", "-p", name], { cwd: dir, env, encoding: "utf8" });
    assert.equal(cargo.status, 0, `cargo check failed:\n${cargo.stderr}`);
    const web = path.join(dir, "apps", name, "web");
    fs.symlinkSync(
      path.join(ROOT, "apps", "agent-witness", "web", "node_modules"),
      path.join(web, "node_modules"),
    );
    const tsc = path.join(web, "node_modules", ".bin", "tsc");
    const ts = spawnSync(tsc, ["--noEmit"], { cwd: web, encoding: "utf8" });
    assert.equal(ts.status, 0, `typecheck failed:\n${ts.stdout}${ts.stderr}`);
  });
});
