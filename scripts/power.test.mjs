// Checks for the Kyrbeis power (K5.1 to K5.9). Written before the folder exists (task 6.1).
// The schema rules are inline from Agent Plugins 1.0.0, so the test needs no network.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { parseFrontMatter } from "./support/frontmatter.mjs";
import { findSecrets, lineCount, walk } from "./support/scan.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const POWER = path.join(ROOT, "power");
const SKILLS = ["record-agent-actions", "verify-history"];
const ALLOWED_FIELDS = [
  "$schema",
  "name",
  "version",
  "description",
  "author",
  "homepage",
  "repository",
  "license",
  "keywords",
  "extensions",
];
const KEYWORDS = [
  "audit trail",
  "tamper-evident",
  "append-only ledger",
  "QLDB",
  "verify history",
  "agent actions",
];
const TOOLS = ["record_fact", "history", "head", "verify", "get_digest", "prove"];

// Variable reference text as written in mcp.json.
const ref = (v) => `$\{${v}}`;
const at = (...parts) => path.join(POWER, ...parts);

// Reads a file under power/; a missing file fails with a message naming the path.
function read(...parts) {
  const file = at(...parts);
  assert.ok(fs.existsSync(file), `missing file: power/${parts.join("/")}`);
  return fs.readFileSync(file, "utf8");
}

function readJson(...parts) {
  const text = read(...parts);
  try {
    return JSON.parse(text);
  } catch (e) {
    assert.fail(`power/${parts.join("/")} is not valid JSON: ${e.message}`);
  }
}

function skill(name) {
  const rel = `power/skills/${name}/SKILL.md`;
  const parsed = parseFrontMatter(read("skills", name, "SKILL.md"));
  assert.ok(parsed, `${rel} has no front matter`);
  return { rel, ...parsed };
}

test("power has exactly plugin.json, mcp.json, README.md and skills", () => {
  assert.ok(fs.existsSync(POWER), "missing folder: power/");
  assert.deepEqual(fs.readdirSync(POWER).sort(), [
    "README.md",
    "mcp.json",
    "plugin.json",
    "skills",
  ]);
});

test("plugin.json uses only fields the schema permits", () => {
  const plugin = readJson("plugin.json");
  for (const key of Object.keys(plugin)) {
    assert.ok(ALLOWED_FIELDS.includes(key), `plugin.json has a field the schema forbids: ${key}`);
  }
  assert.equal(
    plugin.$schema,
    "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json",
    "plugin.json $schema must be the 1.0.0 canonical URL",
  );
  const author = plugin.author;
  assert.ok(author && typeof author === "object", "plugin.json needs author");
  for (const key of Object.keys(author)) {
    assert.ok(["name", "email", "url"].includes(key), `author has a forbidden key: ${key}`);
  }
  assert.ok(author.name, "author needs a name");
  assert.ok(!("email" in author), "author must not carry an email (K5.9)");
});

test("plugin.json name is kyrbeis and matches the name pattern", () => {
  const { name } = readJson("plugin.json");
  assert.equal(name, "kyrbeis");
  // Live schema pattern (agent-plugins.org 1.0.0): starts and ends with a letter or digit.
  assert.match(name, /^(?!.*(?:--|\.\.))[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?$/);
  assert.ok(name.length >= 1 && name.length <= 64, "name must be 1 to 64 characters");
});

test("plugin.json version, description, repository and license", () => {
  const plugin = readJson("plugin.json");
  assert.match(plugin.version ?? "", /^\d+\.\d+\.\d+$/, "version must be MAJOR.MINOR.PATCH");
  const d = plugin.description ?? "";
  assert.ok(d.length >= 1 && d.length <= 200, `description length ${d.length}`);
  assert.match(
    plugin.repository ?? "",
    /^https:\/\/github\.com\//,
    "repository must be a GitHub URL",
  );
  assert.ok(plugin.license, "plugin.json needs license");
});

test("plugin.json keywords include the six required phrases", () => {
  const { keywords } = readJson("plugin.json");
  assert.ok(Array.isArray(keywords), "keywords must be an array");
  for (const k of KEYWORDS) assert.ok(keywords.includes(k), `missing keyword: ${k}`);
});

test("mcp.json defines one stdio server kyrbeis with two env entries", () => {
  const mcp = readJson("mcp.json");
  const servers = mcp.mcpServers ?? mcp.servers;
  assert.ok(servers && typeof servers === "object", "mcp.json needs a servers object");
  assert.deepEqual(Object.keys(servers), ["kyrbeis"]);
  const s = servers.kyrbeis;
  assert.equal(s.type, "stdio");
  assert.equal(s.command, "kyrbeis-mcp");
  assert.deepEqual(s.env, {
    KYRBEIS_API_URL: ref("KYRBEIS_API_URL"),
    KYRBEIS_API_TOKEN: ref("KYRBEIS_API_TOKEN"),
  });
});

test("README has at most 40 lines with install, PATH and variable steps in order", () => {
  const text = read("README.md");
  assert.ok(lineCount(at("README.md")) <= 40, "power/README.md is over 40 lines");
  const install = text.search(/install/i);
  const onPath = text.search(/\bPATH\b/);
  const vars = text.search(/KYRBEIS_API_URL/);
  assert.ok(
    install >= 0 && onPath >= 0 && vars >= 0,
    "README misses install, PATH or variable step",
  );
  assert.ok(install < onPath && onPath < vars, "README steps must be install, PATH, variables");
  assert.match(text, /KYRBEIS_API_TOKEN/, "README must name KYRBEIS_API_TOKEN");
});

for (const name of SKILLS) {
  test(`${name}: front matter name equals folder and description has Use when`, () => {
    const { rel, data } = skill(name);
    assert.equal(data.name, name, `${rel} name must equal the folder`);
    const d = data.description ?? "";
    assert.ok(d.length >= 1 && d.length <= 300, `${rel} description length ${d.length}`);
    assert.match(d, /use when/i, `${rel} description needs a "Use when" clause`);
  });
}

test("record-agent-actions has numbered steps and stores no raw content", () => {
  const { rel, body } = skill("record-agent-actions");
  assert.match(body, /^\s*1\.\s/m, `${rel} needs numbered steps`);
  assert.match(body, /^\s*2\.\s/m, `${rel} needs at least two numbered steps`);
  assert.match(body, /tool name/i, `${rel} must say the tool name is stored`);
  assert.match(body, /repo-relative path/i, `${rel} must say the repo-relative path is stored`);
  assert.match(body, /hashes/i, `${rel} must say hashes are stored`);
  assert.match(body, /never raw content/i, `${rel} must say raw content is never stored`);
});

test("verify-history names the six tools, clean and tamper finding", () => {
  const { rel, body } = skill("verify-history");
  for (const tool of TOOLS) assert.ok(body.includes(tool), `${rel} must name tool ${tool}`);
  assert.match(body, /\bclean\b/i, `${rel} must use the word clean`);
  assert.match(body, /tamper finding/i, `${rel} must use the words tamper finding`);
});

test("no file under power/ holds a secret, email, database URL or outside path", () => {
  assert.ok(fs.existsSync(POWER), "missing folder: power/");
  const hits = [];
  for (const file of walk(POWER)) {
    const rel = path.relative(ROOT, file);
    for (const f of findSecrets(fs.readFileSync(file, "utf8"))) {
      hits.push(`${rel}:${f.line} ${f.kind}`);
    }
  }
  assert.deepEqual(hits, [], `secret scan hits:\n${hits.join("\n")}`);
});
