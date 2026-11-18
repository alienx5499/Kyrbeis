// Tests of the Scaffold_Hook, its name script and its steering file (K2.1 to K2.3).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { checkHookFile } from "./support/hooks.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const HOOK = path.join(ROOT, ".kiro/hooks/scaffold-app.json");
const NAME_SCRIPT = path.join(ROOT, "scripts/scaffold/name-from-path.mjs");
const STEERING = path.join(ROOT, ".kiro/steering/scaffold-app.md");

const readHook = () => JSON.parse(fs.readFileSync(HOOK, "utf8")).hooks[0];
const nameFrom = (stdin) =>
  spawnSync("node", [NAME_SCRIPT], { input: stdin, encoding: "utf8", cwd: ROOT });

test("scaffold hook is a PostFileCreate hook that runs the scaffold script", () => {
  const hook = readHook();
  assert.equal(hook.trigger, "PostFileCreate");
  assert.equal(hook.action.type, "command");
  assert.match(hook.action.command, /scripts\/scaffold-app\.mjs/);
  assert.match(hook.action.command, /scripts\/scaffold\/name-from-path\.mjs/);
});

test("scaffold hook file passes the shared hook checks", () => {
  assert.deepEqual(checkHookFile(HOOK, ROOT), []);
});

test("scaffold hook matcher matches only apps/<name>/APP.md", () => {
  const re = new RegExp(readHook().matcher);
  assert.ok(re.test("apps/x/APP.md"));
  assert.ok(re.test("/abs/apps/x/APP.md"));
  assert.ok(!re.test("apps/x/y/APP.md"));
  assert.ok(!re.test("apps/x/APP.md.bak"));
  assert.ok(!re.test("apps/APP.md"));
});

test("name-from-path prints the segment after apps/ from stdin JSON", () => {
  const out = nameFrom(
    JSON.stringify({ hook_event_name: "PostFileCreate", file: "apps/my-app/APP.md" }),
  );
  assert.equal(out.status, 0);
  assert.equal(out.stdout, "my-app\n");
});

test("name-from-path scans all string values, including nested ones and absolute paths", () => {
  const body = {
    cwd: "/work/repo",
    event: { paths: ["README.md", "/work/repo/apps/shop-ledger/APP.md"] },
  };
  assert.equal(nameFrom(JSON.stringify(body)).stdout, "shop-ledger\n");
});

test("name-from-path exits non-zero and prints nothing when no path matches", () => {
  const out = nameFrom(JSON.stringify({ file: "apps/x/y/APP.md", other: "apps/x/APP.md.bak" }));
  assert.notEqual(out.status, 0);
  assert.equal(out.stdout, "");
  assert.match(out.stderr, /APP\.md/);
  assert.notEqual(nameFrom("not json").status, 0);
});

test("scaffold steering is manual and gives one command line taking <name>", () => {
  const text = fs.readFileSync(STEERING, "utf8");
  assert.match(text, /^---\ninclusion: manual\n---\n/);
  const commands = text.split("\n").filter((l) => l.includes("node scripts/scaffold-app.mjs"));
  assert.equal(commands.length, 1);
  assert.match(commands[0], /<name>/);
});

// K7.5 to K7.10: MCP entries, steering includes and hook trigger names.
const MCP = path.join(ROOT, ".kiro/settings/mcp.json");
const HOOKS_DIR = path.join(ROOT, ".kiro/hooks");
const lines = (file) => fs.readFileSync(path.join(ROOT, file), "utf8").split("\n");
const hookTriggers = (name) =>
  JSON.parse(fs.readFileSync(path.join(HOOKS_DIR, name), "utf8")).hooks.map((h) => h.trigger);

test("mcp.json has the context7 entry with the key only as a variable name", () => {
  const servers = JSON.parse(fs.readFileSync(MCP, "utf8")).mcpServers;
  assert.deepEqual(servers.context7, {
    url: "https://mcp.context7.com/mcp",
    headers: { Authorization: `Bearer \${CONTEXT7_API_KEY}` },
  });
});

test("mcp.json keeps the kyrbeis entry unchanged from HEAD, object and lines", () => {
  const head = spawnSync("git", ["show", "HEAD:.kiro/settings/mcp.json"], {
    encoding: "utf8",
    cwd: ROOT,
  });
  assert.equal(head.status, 0);
  const now = fs.readFileSync(MCP, "utf8");
  assert.deepEqual(JSON.parse(now).mcpServers.kyrbeis, JSON.parse(head.stdout).mcpServers.kyrbeis);
  const block = (text) => {
    const all = text.split("\n");
    const start = all.findIndex((l) => l.includes('"kyrbeis": {'));
    const end = all.findIndex((l, i) => i > start && /^ {4}\}/.test(l));
    return all.slice(start, end + 1);
  };
  assert.deepEqual(block(now), block(head.stdout));
});

test("steering files include the vectors file and the table route", () => {
  assert.ok(lines(".kiro/steering/hashing.md").includes("#[[file:skeleton/vectors/vectors.json]]"));
  assert.ok(
    lines(".kiro/steering/tech.md").includes(
      "#[[file:skeleton/crates/kyrbeis-api/src/routes/table.rs]]",
    ),
  );
});

test("existing hooks keep their trigger names", () => {
  assert.deepEqual(hookTriggers("tests-on-save.json"), ["PostFileSave"]);
  assert.deepEqual(hookTriggers("prompt-capture.json"), ["UserPromptSubmit"]);
  assert.ok(hookTriggers("witness.json").includes("Stop"));
  assert.deepEqual(hookTriggers("tests-after-task.json"), ["PostTaskExec"]);
});

test("every hook file in .kiro/hooks passes checkHookFile", () => {
  const files = fs.readdirSync(HOOKS_DIR).filter((f) => f.endsWith(".json"));
  assert.ok(files.length >= 7);
  for (const f of files) assert.deepEqual(checkHookFile(path.join(HOOKS_DIR, f), ROOT), [], f);
});

test("Kit README has the Context7 privacy line", () => {
  const text = fs.readFileSync(path.join(ROOT, "skeleton/kiro-kit/README.md"), "utf8");
  assert.match(text, /Context7 sends library names and queries to a third-party service/);
});

test("context-refresh hook is a PostCompact agent hook that re-reads steering and tasks", () => {
  const file = path.join(HOOKS_DIR, "context-refresh.json");
  assert.ok(fs.existsSync(file), "context-refresh.json exists");
  assert.deepEqual(hookTriggers("context-refresh.json"), ["PostCompact"]);
  const hook = JSON.parse(fs.readFileSync(file, "utf8")).hooks[0];
  assert.equal(hook.action.type, "agent");
  for (const f of [".kiro/steering/product.md", "structure.md", "language.md", "tasks.md"]) {
    assert.ok(hook.action.prompt.includes(f), f);
  }
  assert.deepEqual(checkHookFile(file, ROOT), []);
});
