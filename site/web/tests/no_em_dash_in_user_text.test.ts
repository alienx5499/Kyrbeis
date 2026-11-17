// proves H15.12
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

// vitest runs from the package root (site/web); the repository root is two levels up.
const ROOT = resolve(process.cwd(), "../..");

/** Source of the Kit and the apps; the offline verifier page is user-visible too. */
const SOURCE_DIRS = [
  "skeleton/packages/console-kit/src",
  "site/web/src",
  "apps/agent-witness/web/src",
  "apps/invoice-trail/web/src",
  "apps/invoice-trail/verifier/src",
];
const SOURCE_FILES = ["apps/invoice-trail/verifier/verify.html"];
const CODE = /\.(ts|tsx|css|html)$/;
const EM_DASH = "\u2014";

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
 * The scan. Comments are exempt: block comments, HTML comments and line comments (a `//` at the
 * start of a line or after whitespace, so `https://` stays code). Everything else is user text or
 * code that produces it: a literal em dash, or its escapes `\u2014` and `&mdash;`, is a hit.
 * Returns the 1-based numbers of the offending lines.
 */
function emDashLines(source: string): number[] {
  const blank = (m: string) => m.replace(/[^\n]/g, " ");
  const text = source.replace(/\/\*[\s\S]*?\*\//g, blank).replace(/<!--[\s\S]*?-->/g, blank);
  const hits: number[] = [];
  for (const [i, line] of text.split("\n").entries()) {
    const code = line.replace(/(^|\s)\/\/.*$/, "$1");
    if (/\\u2014|\\u\{2014\}|&mdash;|&#8212;|&#x2014;/i.test(code) || code.includes(EM_DASH)) {
      hits.push(i + 1);
    }
  }
  return hits;
}

describe("no_em_dash_in_user_text (H15.12)", () => {
  it("finds source files to scan", () => {
    const files = SOURCE_DIRS.flatMap((d) => walk(join(ROOT, d)));
    expect(files.length).toBeGreaterThan(60);
  });

  it("holds no em dash in user-visible text of the Kit and the three apps", () => {
    const files = [
      ...SOURCE_DIRS.flatMap((d) => walk(join(ROOT, d))),
      ...SOURCE_FILES.map((f) => join(ROOT, f)),
    ];
    const found = files.flatMap((f) =>
      emDashLines(readFileSync(f, "utf8")).map((n) => `${f.slice(ROOT.length + 1)}:${n}`),
    );
    expect(found).toEqual([]);
  });

  it("negative: flags a string, JSX text, an escape and an entity", () => {
    expect(emDashLines(`const a = "no ${EM_DASH} yes";`)).toEqual([1]);
    expect(emDashLines(`<p>Sealed ${EM_DASH} waiting</p>`)).toEqual([1]);
    expect(emDashLines('const a = "x \\u2014 y";')).toEqual([1]);
    expect(emDashLines("<p>x &mdash; y</p>")).toEqual([1]);
    expect(emDashLines(`ok\nbad ${EM_DASH}`)).toEqual([2]);
  });

  it("exempts comments", () => {
    expect(emDashLines(`// note ${EM_DASH} aside`)).toEqual([]);
    expect(emDashLines(`const a = 1; // note ${EM_DASH} aside`)).toEqual([]);
    expect(emDashLines(`/** a ${EM_DASH} b */`)).toEqual([]);
    expect(emDashLines(`/*\n ${EM_DASH}\n*/`)).toEqual([]);
    expect(emDashLines(`<!-- ${EM_DASH} -->`)).toEqual([]);
    expect(emDashLines(`{/* ${EM_DASH} */}`)).toEqual([]);
  });

  it("does not treat a URL as a comment", () => {
    expect(emDashLines(`const u = "https://a.example/${EM_DASH}";`)).toEqual([1]);
  });
});
