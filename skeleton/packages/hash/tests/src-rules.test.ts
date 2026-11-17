// proves HTS-10.4, HTS-10.5 (H17.1)
import { describe, expect, it } from "vitest";

const SOURCES = import.meta.glob("../src/**/*.ts", {
  query: "?raw",
  import: "default",
  eager: true,
});

const MAX_LINES = 280;

const BUILTINS = new Set([
  "assert",
  "async_hooks",
  "buffer",
  "child_process",
  "cluster",
  "console",
  "constants",
  "crypto",
  "dgram",
  "diagnostics_channel",
  "dns",
  "domain",
  "events",
  "fs",
  "http",
  "http2",
  "https",
  "inspector",
  "module",
  "net",
  "os",
  "path",
  "perf_hooks",
  "process",
  "punycode",
  "querystring",
  "readline",
  "repl",
  "stream",
  "string_decoder",
  "timers",
  "tls",
  "trace_events",
  "tty",
  "url",
  "util",
  "v8",
  "vm",
  "wasi",
  "worker_threads",
  "zlib",
]);

const TOKENS =
  /\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`/g;

/** Code with comments removed; string literals kept (import specifiers live there). */
function withoutComments(text: string): string {
  return text.replace(TOKENS, (m) => (m.startsWith("/") ? " " : m));
}

/** Code with comments removed and string literals emptied. */
function codeOnly(text: string): string {
  return text.replace(TOKENS, (m) => (m.startsWith("/") ? " " : '""'));
}

function nodeImports(text: string): string[] {
  const found: string[] = [];
  const re = /(?:\bfrom|\bimport|\brequire)\s*\(?\s*["']([^"']+)["']/g;
  for (const m of withoutComments(text).matchAll(re)) {
    const spec = m[1] ?? "";
    const root = spec.split("/")[0] ?? "";
    if (spec.startsWith("node:") || BUILTINS.has(root)) found.push(spec);
  }
  return found;
}

function nodeGlobals(text: string): string[] {
  const code = codeOnly(text);
  const found: string[] = [];
  if (/\bBuffer\b/.test(code)) found.push("Buffer");
  if (/\bprocess\s*\./.test(code)) found.push("process.");
  return found;
}

function anyTypes(text: string): string[] {
  const code = codeOnly(text);
  const found: string[] = [];
  if (/:\s*any\b/.test(code)) found.push(": any");
  if (/\bas\s+any\b/.test(code)) found.push("as any");
  if (/<\s*any\s*[>,]|,\s*any\s*>/.test(code)) found.push("<any>");
  if (/\bany\s*\[\s*\]/.test(code)) found.push("any[]");
  return found;
}

function lineCount(text: string): number {
  if (text.length === 0) return 0;
  const lines = text.split("\n");
  return text.endsWith("\n") ? lines.length - 1 : lines.length;
}

const files = Object.entries(SOURCES).map(([name, text]) => ({ name, text }));

describe("hash package source rules", () => {
  it("finds the source files", () => {
    expect(files.length).toBeGreaterThan(5);
  });

  it("src_has_no_node_imports_or_any", () => {
    const bad = files
      .map((f) => ({
        name: f.name,
        hits: [...nodeImports(f.text), ...nodeGlobals(f.text), ...anyTypes(f.text)],
      }))
      .filter((f) => f.hits.length > 0);
    expect(bad).toEqual([]);
  });

  it("keeps every source file within 280 lines", () => {
    expect(files.filter((f) => lineCount(f.text) > MAX_LINES).map((f) => f.name)).toEqual([]);
  });
});

describe("source scanners can fail", () => {
  it("flags node: and bare builtin imports", () => {
    expect(nodeImports('import "node:fs";')).toEqual(["node:fs"]);
    expect(nodeImports('import { x } from "node:crypto";')).toEqual(["node:crypto"]);
    expect(nodeImports("import fs from 'fs';")).toEqual(["fs"]);
    expect(nodeImports('import { join } from "path";')).toEqual(["path"]);
    expect(nodeImports('import { Buffer } from "buffer";')).toEqual(["buffer"]);
    expect(nodeImports('const c = require("crypto");')).toEqual(["crypto"]);
    expect(nodeImports('const m = await import("fs/promises");')).toEqual(["fs/promises"]);
  });

  it("does not flag relative imports, other packages or comments", () => {
    expect(nodeImports('import { a } from "./path.js";')).toEqual([]);
    expect(nodeImports('import { a } from "./fs";')).toEqual([]);
    expect(nodeImports('// import fs from "fs";')).toEqual([]);
    expect(nodeImports('/* import "node:fs" */')).toEqual([]);
  });

  it("flags Buffer and process.", () => {
    expect(nodeGlobals("const b = Buffer.from(x);")).toEqual(["Buffer"]);
    expect(nodeGlobals("const e = process.env.X;")).toEqual(["process."]);
    expect(nodeGlobals("const s = 'Buffer process.env';")).toEqual([]);
    expect(nodeGlobals("// Buffer and process.exit")).toEqual([]);
    expect(nodeGlobals("const bufferSize = 1;")).toEqual([]);
  });

  it("flags the any type in each form", () => {
    expect(anyTypes("let x: any = 1;")).toContain(": any");
    expect(anyTypes("const y = z as any;")).toContain("as any");
    expect(anyTypes("const y = <any>z;")).toContain("<any>");
    expect(anyTypes("const m: Map<string, any> = new Map();")).toContain("<any>");
    expect(anyTypes("const a: any[] = [];")).not.toEqual([]);
  });

  it("does not flag the word any in comments, strings or names", () => {
    expect(anyTypes("// any entry\nconst a = 1;")).toEqual([]);
    expect(anyTypes("/** Rejects if any entry is bad. */")).toEqual([]);
    expect(anyTypes('throw new Error("not any of these");')).toEqual([]);
    expect(anyTypes("const company: string = '';")).toEqual([]);
  });

  it("counts lines", () => {
    expect(lineCount("a\n".repeat(MAX_LINES + 1))).toBe(MAX_LINES + 1);
    expect(lineCount("a\n".repeat(MAX_LINES))).toBe(MAX_LINES);
  });
});
