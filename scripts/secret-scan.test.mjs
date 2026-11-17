// Task 9.3 (H9.3): no secret-like values in the repository. Allowed forms come from security.md:
// the password-less localhost CI URL and obviously fake values on reserved hosts such as db.example.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const SKIP_DIRS = new Set(["node_modules", "target", ".next", ".git", "dist", "build", "out"]);
const SKIP_FILES = /(^|\/)(pnpm-lock\.yaml|Cargo\.lock|tsconfig\.tsbuildinfo)$/;
const BINARY = /\.(png|jpe?g|gif|webp|ico|woff2?|ttf|otf|pdf|zip|gz|ots|bin)$/i;
const RESERVED_HOST = /(^|\.)(example|example\.com|example\.org|invalid|test|localhost)$/i;

const PLACEHOLDER = /^(\$\{?\w+\}?|<[^>]*>|\{[^}]*\}|\$\{[^}]*\}|x+|\*+|redacted|changeme)$/i;

function urlFindings(line) {
  const found = [];
  for (const m of line.matchAll(
    /\b[a-z][a-z0-9+.-]*:\/\/([^\s:/@"'`]+):([^\s@"'`/]*)@([^\s/:"'`?#]+)/gi,
  )) {
    const [, , password, host] = m;
    if (password === "") continue;
    if (PLACEHOLDER.test(password)) continue;
    if (RESERVED_HOST.test(host) && host.toLowerCase() !== "localhost") continue;
    found.push("url-with-password");
  }
  return found;
}

const LINE_RULES = [
  ["private-key-block", /-----BEGIN [A-Z ]*PRIVATE KEY(?: BLOCK)?-----/],
  ["github-token", /\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})/],
  ["sk-token", /\bsk-[A-Za-z0-9_-]{20,}/],
  ["aws-key-id", /\bAKIA[0-9A-Z]{16}\b/],
  [
    "long-token-on-key-name",
    /\b\w*(?:key|token|secret|passw(?:or)?d|credential)\w*["']?\s*[:=]\s*["']?(?![a-z]+:\/\/)(?:[0-9a-f]{32,}|[A-Za-z0-9+/_-]{40,}={0,2})["']?(?![\w+/=-])/i,
  ],
];

export function scanText(text) {
  const out = [];
  text.split("\n").forEach((line, i) => {
    for (const [rule, re] of LINE_RULES) if (re.test(line)) out.push({ line: i + 1, rule });
    for (const rule of urlFindings(line)) out.push({ line: i + 1, rule });
  });
  return out;
}

function listFiles() {
  try {
    const out = execFileSync(
      "git",
      ["ls-files", "-z", "--cached", "--others", "--exclude-standard"],
      {
        cwd: root,
        encoding: "utf8",
        maxBuffer: 1 << 26,
      },
    );
    return out.split("\0").filter(Boolean);
  } catch {
    const files = [];
    const walk = (dir) => {
      for (const name of readdirSync(dir)) {
        if (SKIP_DIRS.has(name)) continue;
        const p = join(dir, name);
        if (statSync(p).isDirectory()) walk(p);
        else files.push(relative(root, p));
      }
    };
    walk(root);
    return files;
  }
}

const skipped = (f) =>
  f.split("/").some((p) => SKIP_DIRS.has(p)) || SKIP_FILES.test(f) || BINARY.test(f);

test("no_secret_like_values_in_repo", () => {
  const findings = [];
  const files = listFiles().filter((f) => !skipped(f));
  assert.ok(files.length > 100, "the scan must see the repository files");
  for (const f of files) {
    if (/(^|\/)\.env(\..*)?$/.test(f) && !f.endsWith(".env.example")) {
      findings.push(`${f}: committed .env file`);
      continue;
    }
    let text;
    try {
      if (!statSync(join(root, f)).isFile()) continue;
      text = readFileSync(join(root, f), "utf8");
    } catch {
      continue;
    }
    for (const x of scanText(text)) findings.push(`${f}:${x.line} ${x.rule}`);
  }
  assert.deepEqual(findings, [], "secret-like values found (paths and lines only)");
});

test("scan_flags_fake_secrets_assembled_in_memory", () => {
  const hex = "ab12".repeat(10);
  const dash = "-".repeat(5);
  const cases = {
    "private-key-block": `${dash}BEGIN RSA PRIVATE KEY${dash}`,
    "github-token": `x = "gh${"p_"}${"A1b2".repeat(9)}"`,
    "sk-token": `k = s${"k-"}${"Zy9".repeat(8)}`,
    "aws-key-id": `id AK${"IA"}${"ABCD1234".repeat(2)}`,
    "long-token-on-key-name": `API_${"TOKEN"}=${hex}`,
    "url-with-password": `DATABASE_URL=postgres://app:${"hunter" + "2"}@db.prod.internal:5432/app`,
  };
  for (const [rule, text] of Object.entries(cases)) {
    assert.ok(
      scanText(text).some((f) => f.rule === rule),
      `${rule} must be flagged`,
    );
  }
});

test("scan_allows_the_forms_in_security_md", () => {
  const D = "$";
  const ok = [
    "DATABASE_URL: postgres://postgres@localhost:5432/postgres",
    ["u = postgres://sandbox_tamper:", D, "{PW}@localhost:5432/x"].join(""),
    "u = postgres://user:pw@db.example:5432/x",
    `KYRBEIS_API_TOKEN=${D}{KYRBEIS_API_TOKEN}`,
    "token: process.env.SOME_VALUE",
  ];
  for (const text of ok) assert.deepEqual(scanText(text), [], text);
});
