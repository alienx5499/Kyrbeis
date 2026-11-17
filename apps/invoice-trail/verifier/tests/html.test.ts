// Requirement I11.1: verify.html is built from the shared hash code and makes no network request.
//
// How the build is run: the test imports `buildHtml()` from `../build.mjs`
// (`buildHtml(): Promise<string>`, returns the HTML text without writing any file)
// and compares the result with the committed `verify.html`. Nothing is written to
// disk, so no temporary location is needed. When `build.mjs` runs directly it
// writes `verify.html` next to itself.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { must } from "./must.js";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const htmlPath = join(root, "verify.html");
const buildPath = join(root, "build.mjs");

function committedHtml(): string {
  expect(existsSync(htmlPath), "verify.html must be committed").toBe(true);
  return readFileSync(htmlPath, "utf8");
}

async function builtHtml(): Promise<string> {
  expect(existsSync(buildPath), "build.mjs must exist").toBe(true);
  const mod = (await import(pathToFileURL(buildPath).href)) as {
    buildHtml?: () => Promise<string>;
  };
  expect(typeof mod.buildHtml, "build.mjs must export buildHtml()").toBe("function");
  return must(mod.buildHtml)();
}

function scriptBodies(html: string): string[] {
  return [...html.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi)].map((m) => m[1] ?? "");
}

// Kit colour tokens, read as text because the verifier must not import the Kit.
function kitColors(name: "light" | "dark"): Record<string, string> {
  const src = readFileSync(
    join(root, "..", "..", "..", "skeleton", "packages", "console-kit", "src", "tokens.ts"),
    "utf8",
  );
  const start = src.indexOf(`export const ${name}: Tokens`);
  const block = src.slice(start, src.indexOf("...shared", start));
  const out: Record<string, string> = {};
  for (const m of block.matchAll(/^\s+(\w+): "([^"]+)",/gm)) {
    out[must(m[1]).replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`)] = must(m[2]);
  }
  return out;
}

// Formatting-proof value: no whitespace, and a bare ".28" equals "0.28".
function norm(value: string): string {
  return value.replace(/\s+/g, "").replace(/(^|[^\d])\.(\d)/g, "$10.$2");
}

function normAll(map: Record<string, string>): Record<string, string> {
  return Object.fromEntries(Object.entries(map).map(([k, v]) => [k, norm(v)]));
}

function declared(css: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const m of css.matchAll(/--color-([a-z-]+)\s*:\s*([^;]+);/g))
    out[must(m[1])] = must(m[2]).trim();
  return out;
}

function styleText(html: string): string {
  return /<style>([\s\S]*?)<\/style>/.exec(html)?.[1] ?? "";
}

describe("verify.html look (D12)", () => {
  // proves D12.1
  it("verifier_tokens_match_kit light", () => {
    const css = styleText(committedHtml());
    const dark = css.indexOf("prefers-color-scheme: dark");
    expect(dark).toBeGreaterThan(0);
    const light = declared(css.slice(0, dark));
    const kit = kitColors("light");
    expect(Object.keys(kit).length).toBeGreaterThan(10);
    expect(normAll(light)).toEqual(normAll(kit));
  });

  // proves D12.1
  it("verifier_tokens_match_kit dark", () => {
    const css = styleText(committedHtml());
    const dark = declared(css.slice(css.indexOf("prefers-color-scheme: dark")));
    expect(normAll(dark)).toEqual(normAll(kitColors("dark")));
  });

  // proves D12.2
  it("verifier_uses_kalam_stack_and_no_font_download", () => {
    const html = committedHtml();
    const css = styleText(html);
    expect(css.replace(/\s+/g, "")).toContain('Kalam,"ComicSansMS",cursive');
    expect(/@font-face/i.test(html)).toBe(false);
    expect(/url\(/i.test(css)).toBe(false);
    expect(/https?:|\/\//.test(css)).toBe(false);
  });

  // proves D12.4
  it("verifier_red_text_uses_red_text_token", () => {
    const css = styleText(committedHtml());
    expect(css).toMatch(/\.failed\s*\{\s*color:\s*var\(--color-red-text\)/);
    expect(css).toMatch(/\.reason\s*\{[^}]*color:\s*var\(--color-red-text\)/);
    expect(css).toMatch(/li\.failed \.label\s*\{[^}]*text-decoration-color:\s*var\(--color-red\)/);
  });

  // proves D12.4
  it("verifier_shows_tick_and_red_strike", () => {
    const html = committedHtml();
    expect(html).toMatch(/\.failed[^{]*\{[^}]*line-through/);
    expect(html).toMatch(/\.failed[^{]*\{[^}]*var\(--color-red\)/);
    expect(html).toContain("<svg");
    expect(html.includes("/*STYLE*/")).toBe(false);
  });
});

describe("verify.html (I11.1)", () => {
  // proves I11.1
  it("verify_html_is_up_to_date", async () => {
    const built = await builtHtml();
    const committed = committedHtml();
    expect(built.length).toBeGreaterThan(0);
    expect(
      committed === built,
      "verify.html differs from a fresh build; run `node build.mjs`",
    ).toBe(true);
  });

  // proves I11.1
  it("verify_html_makes_no_network_request", () => {
    const html = committedHtml();
    expect(html.length).toBeGreaterThan(0);

    // No network APIs anywhere in the file (page, template or inlined hash code).
    const forbiddenApis = [
      "fetch(",
      "XMLHttpRequest",
      "WebSocket",
      "sendBeacon",
      "EventSource",
      "importScripts",
      "import(",
    ];
    for (const needle of forbiddenApis) {
      expect(html.includes(needle), `verify.html contains ${needle}`).toBe(false);
    }

    // No http: or https: URL of any kind.
    expect(/https?:/i.test(html), "verify.html contains an http: or https: URL").toBe(false);

    // No src= or href= pointing to another host (absolute or protocol-relative).
    const external =
      /\b(?:src|href|action|poster|data)\s*=\s*["']?\s*(?:[a-z][a-z0-9+.-]*:)?\/\//gi;
    expect(html.match(external), "external src/href found").toBeNull();

    // The inlined script is the only script: no <script src=>, no <link>, no CSS @import or url().
    expect(/<script\b[^>]*\bsrc\s*=/i.test(html), "external <script src>").toBe(false);
    expect(/<link\b/i.test(html), "<link> element").toBe(false);
    expect(/@import\b/i.test(html), "CSS @import").toBe(false);
    expect(/url\(\s*["']?\s*(?:[a-z][a-z0-9+.-]*:)?\/\//i.test(html), "external url()").toBe(false);

    // The inlined script does not load anything either.
    const bodies = scriptBodies(html);
    expect(bodies.length, "expected an inlined script").toBeGreaterThan(0);
    for (const body of bodies) {
      expect(/\bimport\s+[^;]*\bfrom\b/.test(body), "ES import in inlined script").toBe(false);
      expect(/\brequire\s*\(/.test(body), "require() in inlined script").toBe(false);
      expect(/createElement\(\s*["']script["']\s*\)/.test(body), "dynamic script element").toBe(
        false,
      );
    }
  });

  // proves I11.1
  it("verify_html_declares_csp_default_src_none", () => {
    const html = committedHtml();
    const meta = html.match(/<meta\b[^>]*http-equiv\s*=\s*["']Content-Security-Policy["'][^>]*>/i);
    expect(meta, "CSP meta element missing").not.toBeNull();
    const content = must(meta)[0].match(/\bcontent\s*=\s*"([^"]*)"/i);
    expect(content, "CSP meta has no content attribute").not.toBeNull();
    const directives = (must(content)[1] ?? "").split(";").map((d) => d.trim());
    expect(directives).toContain("default-src 'none'");
    for (const d of directives) {
      expect(/^(connect|img|frame|font|media|object)-src\b/.test(d), `CSP allows ${d}`).toBe(false);
    }
  });
});
