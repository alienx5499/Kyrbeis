// proves H15.2
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

// vitest runs from the package root; the repository root is three levels up.
const ROOT = resolve(process.cwd(), "../../..");

/** Directories holding code and CSS of the Kit and the three apps (not tests, not build output). */
const SOURCE_DIRS = [
  "skeleton/packages/console-kit/src",
  "site/web/src",
  "apps/agent-witness/web/src",
  "apps/invoice-trail/web/src",
  "apps/invoice-trail/verifier/src",
];
const SOURCE_FILES = ["apps/invoice-trail/verifier/verify.html"];
const CODE = /\.(ts|tsx|css|html)$/;

function walk(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    if (name === "node_modules" || name === ".next") continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, out);
    else if (CODE.test(name)) out.push(path);
  }
  return out;
}

/**
 * Lines that say "ghost" in code or CSS, comments included. Copy is exempt: a line whose
 * only "ghost" sits in JSX text or in a quoted sentence of more than one word is not reported.
 */
function ghostLines(source: string): string[] {
  const hits: string[] = [];
  for (const [i, line] of source.split("\n").entries()) {
    if (!/ghost/i.test(line)) continue;
    const jsxText = /^\s*[^<>{}=;"'`]*\bghost\b[^<>{}=;"'`]*$/i.test(line);
    const sentence = /["'`][^"'`]*\s[^"'`]*\bghost\b[^"'`]*["'`]/i.test(line);
    const comment = /^\s*(\/\/|\/\*|\*)/.test(line);
    const identifier = /[\w-]ghost|ghost[\w-]|["'.`]ghost\b|\bghost["'`:]/i.test(line);
    if (comment || identifier || !(jsxText || sentence)) hits.push(`${i + 1}: ${line.trim()}`);
  }
  return hits;
}

describe("no_ghost_in_code_or_css (H15.2)", () => {
  it("finds source files to scan", () => {
    const files = SOURCE_DIRS.flatMap((d) => walk(join(ROOT, d)));
    expect(files.length).toBeGreaterThan(40);
  });

  it("says superseded revision, never ghost, in code and CSS of the Kit and the apps", () => {
    const files = [
      ...SOURCE_DIRS.flatMap((d) => walk(join(ROOT, d))),
      ...SOURCE_FILES.map((f) => join(ROOT, f)),
    ];
    const found = files.flatMap((f) =>
      ghostLines(readFileSync(f, "utf8")).map((l) => `${f.slice(ROOT.length + 1)}:${l}`),
    );
    expect(found).toEqual([]);
  });

  it("negative: flags class names, variables, variants and identifiers", () => {
    expect(ghostLines('className="ghost kk-rev kk-rev-ghost"')).toHaveLength(1);
    expect(ghostLines(".ghost{opacity:0.6}")).toHaveLength(1);
    expect(ghostLines("--color-ghost-border:#4a4d55;")).toHaveLength(1);
    expect(ghostLines('<Button variant="ghost" href="#a">')).toHaveLength(1);
    expect(ghostLines("const ghostBorder = 1;")).toHaveLength(1);
    expect(ghostLines("export type V = 'primary' | 'ghost';")).toHaveLength(1);
  });

  it("negative: flags a comment", () => {
    expect(ghostLines("/** the ghost link (D8.6). */")).toHaveLength(1);
  });

  it("exempts copy: a sentence a visitor reads may keep the word", () => {
    expect(ghostLines('const note = "Older versions show as a ghost of the invoice";')).toEqual([]);
    expect(ghostLines("    Older versions appear as a ghost of the invoice.")).toEqual([]);
  });
});
