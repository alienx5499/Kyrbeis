// proves C1.4, C2.3, C12.2, C12.3, C12.5, C13.9
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const SRC = join(dirname(fileURLToPath(import.meta.url)), "..", "src");
const MAX_LINES = 280;

function listSources(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...listSources(full));
    else if (/\.(ts|tsx)$/.test(entry.name)) out.push(full);
  }
  return out.sort();
}

function hasAuthorization(text: string): boolean {
  return /authorization/i.test(text);
}

function hasDangerousHtml(text: string): boolean {
  return text.includes("dangerouslySetInnerHTML");
}

/** The single file allowed raw HTML: it renders the constant from theme/boot.ts and nothing else. */
const BOOT_EXCEPTION = join("theme", "ThemeBootScript.tsx");

/** Every expression passed as `__html`. */
function htmlSources(text: string): string[] {
  return [...text.matchAll(/__html:\s*([^}\s]+)/g)].map((m) => m[1] ?? "");
}

function importsFromNext(text: string): boolean {
  return (
    /(?:\bfrom\s*|\bimport\s*\(?\s*|\brequire\s*\(\s*)["']next(?:\/[^"']*)?["']/.test(text) ||
    /^\s*import\s+["']next(?:\/[^"']*)?["']/m.test(text)
  );
}

function lineCount(text: string): number {
  if (text.length === 0) return 0;
  const lines = text.split("\n");
  return text.endsWith("\n") ? lines.length - 1 : lines.length;
}

const SECRET_PATTERNS: Array<[string, RegExp]> = [
  ["sk- key", /\bsk-[A-Za-z0-9_-]{16,}/],
  ["github token", /\bgh[pousr]_[A-Za-z0-9]{20,}/],
  ["aws key id", /\bAKIA[0-9A-Z]{12,}/],
  ["private key header", /-----BEGIN [A-Z ]*PRIVATE KEY-----/],
  ["url with credentials", /\b[a-z][a-z0-9+.-]*:\/\/[^\s/:@"'`]+:[^\s/@"'`]+@/i],
  ["email", /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}/],
];

function findSecrets(text: string): string[] {
  const found: string[] = [];
  for (const [name, re] of SECRET_PATTERNS) if (re.test(text)) found.push(name);
  for (const m of text.matchAll(/[A-Za-z0-9+/=_-]{40,}/g)) {
    if (/^[0-9a-f]{64}$/i.test(m[0])) continue;
    found.push("long token");
    break;
  }
  return found;
}

const files = listSources(SRC).map((f) => ({
  name: relative(SRC, f),
  text: readFileSync(f, "utf8"),
}));

describe("console-kit source files", () => {
  it("finds source files", () => {
    expect(files.length).toBeGreaterThan(0);
  });

  it("has no Authorization header handling", () => {
    expect(files.filter((f) => hasAuthorization(f.text)).map((f) => f.name)).toEqual([]);
  });

  it("never uses dangerouslySetInnerHTML, except the one theme boot script", () => {
    expect(files.filter((f) => hasDangerousHtml(f.text)).map((f) => f.name)).toEqual([
      BOOT_EXCEPTION,
    ]);
  });

  it("lets the exception inject only the constant boot script", () => {
    const text = files.find((f) => f.name === BOOT_EXCEPTION)?.text ?? "";
    expect(htmlSources(text)).toEqual(["themeBootScript"]);
    expect(text).toMatch(/import \{ themeBootScript \} from "\.\/boot\.js";/);
    expect(text).not.toMatch(/\bprops\b|\(\{/);
  });

  it("never imports from next", () => {
    expect(files.filter((f) => importsFromNext(f.text)).map((f) => f.name)).toEqual([]);
  });

  it(`keeps every file within ${MAX_LINES} lines`, () => {
    expect(files.filter((f) => lineCount(f.text) > MAX_LINES).map((f) => f.name)).toEqual([]);
  });

  it("holds no secret-looking values", () => {
    const bad = files
      .map((f) => ({ name: f.name, hits: findSecrets(f.text) }))
      .filter((f) => f.hits.length > 0);
    expect(bad).toEqual([]);
  });
});

describe("scanner functions can fail", () => {
  it("detects Authorization in any case", () => {
    expect(hasAuthorization('headers: { Authorization: "x" }')).toBe(true);
    expect(hasAuthorization("set AUTHORIZATION")).toBe(true);
    expect(hasAuthorization("authorization")).toBe(true);
    expect(hasAuthorization("const ok = 1")).toBe(false);
  });

  it("detects dangerouslySetInnerHTML", () => {
    expect(hasDangerousHtml("<div dangerouslySetInnerHTML={{ __html: x }} />")).toBe(true);
    expect(hasDangerousHtml("<div>{x}</div>")).toBe(false);
  });

  it("finds every __html source", () => {
    expect(htmlSources("{{ __html: themeBootScript }} {{ __html: props.x }}")).toEqual([
      "themeBootScript",
      "props.x",
    ]);
  });

  it("detects imports from next", () => {
    expect(importsFromNext('import Link from "next/link";')).toBe(true);
    expect(importsFromNext("import { x } from 'next';")).toBe(true);
    expect(importsFromNext('import "next/font";')).toBe(true);
    expect(importsFromNext('const m = await import("next/navigation");')).toBe(true);
    expect(importsFromNext('import { x } from "./next-step";')).toBe(false);
    expect(importsFromNext('import { x } from "react";')).toBe(false);
  });

  it("counts lines", () => {
    const big = "a\n".repeat(MAX_LINES + 1);
    expect(lineCount(big)).toBe(MAX_LINES + 1);
    expect(lineCount("a\n".repeat(MAX_LINES))).toBe(MAX_LINES);
    expect(lineCount("")).toBe(0);
  });

  it("detects secret-looking values", () => {
    const sk = `sk-${"a".repeat(24)}`;
    const gh = `ghp_${"A".repeat(30)}`;
    const aws = "AK" + "IA" + "ABCDEFGHIJKLMNOP";
    const pem = "-----BEGIN " + "RSA PRIVATE KEY-----";
    const pg = "postgres" + "://user:hunter2@db.example.org/app";
    const mail = "someone" + "@" + "example.org";
    const longTok = "Zm9v".repeat(12);
    expect(findSecrets(sk)).toContain("sk- key");
    expect(findSecrets(gh)).toContain("github token");
    expect(findSecrets(aws)).toContain("aws key id");
    expect(findSecrets(pem)).toContain("private key header");
    expect(findSecrets(pg)).toContain("url with credentials");
    expect(findSecrets(mail)).toContain("email");
    expect(findSecrets(longTok)).toContain("long token");
    expect(findSecrets(`${"a".repeat(63)}0${"b".repeat(10)}`)).toContain("long token");
  });

  it("allows 64-hex digests and ordinary text", () => {
    expect(findSecrets(`const root = '${"ab12".repeat(16)}';`)).toEqual([]);
    expect(findSecrets("postgres://host/db and @kyrbeis/hash")).toEqual([]);
  });
});
