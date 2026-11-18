// Task 1.1 (H1.1 to H1.4): Biome is pinned and configured as the spec says.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const readJson = (name) => JSON.parse(readFileSync(new URL(name, root), "utf8"));
const VERSION = readJson("package.json").devDependencies?.["@biomejs/biome"];

test("biome_dependency_is_exact_root_dev_dependency", () => {
  assert.match(VERSION ?? "", /^\d+\.\d+\.\d+$/, "exact version, no range");
});

test("biome_schema_matches_version", () => {
  const cfg = readJson("biome.json");
  assert.equal(cfg.$schema, `https://biomejs.dev/schemas/${VERSION}/schema.json`);
});

test("biome_vcs_is_off", () => {
  assert.equal(readJson("biome.json").vcs?.enabled, false);
});

test("biome_formatter_settings", () => {
  const { formatter, javascript } = readJson("biome.json");
  assert.equal(formatter.enabled, true);
  assert.equal(formatter.indentStyle, "space");
  assert.equal(formatter.indentWidth, 2);
  assert.equal(formatter.lineWidth, 100);
  assert.equal(javascript.formatter.quoteStyle, "double");
  assert.equal(javascript.formatter.semicolons, "always");
});

test("biome_linter_recommended_and_organize_imports_on", () => {
  const cfg = readJson("biome.json");
  assert.equal(cfg.linter.enabled, true);
  assert.equal(cfg.linter.rules.preset, "recommended");
  assert.equal(cfg.assist.enabled, true);
  assert.equal(cfg.assist.actions.source.organizeImports, "on");
});

test("biome_files_includes_skips_everything_required", () => {
  const includes = readJson("biome.json").files.includes;
  assert.equal(includes[0], "**");
  const skips = [
    "!**/node_modules",
    "!**/dist",
    "!**/.next",
    "!**/.vercel",
    "!**/target",
    "!**/next-env.d.ts",
    "!**/*.tsbuildinfo",
    "!**/.env*",
    "!skeleton/vectors",
    "!skeleton/fixtures/api",
    "!**/*.md",
    "!**/public",
    "!**/verify.html",
    "!.kiro/specs/**/tasks.meta.json",
  ];
  for (const skip of skips) {
    assert.ok(includes.includes(skip), `files.includes lacks ${skip}`);
  }
});

test("biome_scripts_are_defined", () => {
  const { scripts } = readJson("package.json");
  assert.equal(scripts.lint, "biome check .");
  assert.equal(scripts.format, "biome format --write .");
  assert.equal(scripts.check, "biome check --write .");
});

test("biome_no_rule_is_switched_off", () => {
  const offenders = [];
  const walk = (value, path) => {
    if (value === "off") offenders.push(path);
    else if (value && typeof value === "object") {
      for (const [key, inner] of Object.entries(value)) walk(inner, `${path}.${key}`);
    }
  };
  walk(readJson("biome.json").linter, "linter");
  assert.deepEqual(offenders, []);
});

// Task 1.2 (H1.5, H1.6): CI runs the lint script; steering names Biome.
const readText = (name) => readFileSync(new URL(name, root), "utf8");

test("ci_runs_pnpm_lint_after_install", () => {
  const lines = readText(".github/workflows/ci.yml")
    .split("\n")
    .map((l) => l.trim());
  const install = lines.indexOf("- run: pnpm install --frozen-lockfile");
  const lint = lines.indexOf("- run: pnpm lint");
  assert.ok(install >= 0, "ci has no install step");
  assert.ok(lint > install, "ci lacks a `pnpm lint` step after install");
});

test("tech_steering_has_biome_line", () => {
  assert.match(readText(".kiro/steering/tech.md"), /^- .*Biome.*$/m);
});

test("testing_steering_has_biome_line", () => {
  assert.match(readText(".kiro/steering/testing.md"), /^- .*Biome.*$/m);
});
