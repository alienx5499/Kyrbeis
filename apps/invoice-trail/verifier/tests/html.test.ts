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
  return mod.buildHtml!();
}

function scriptBodies(html: string): string[] {
  return [...html.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi)].map((m) => m[1] ?? "");
}

describe("verify.html (I11.1)", () => {
  // proves I11.1
  it("verify_html_is_up_to_date", async () => {
    const built = await builtHtml();
    const committed = committedHtml();
    expect(built.length).toBeGreaterThan(0);
    expect(committed === built, "verify.html differs from a fresh build; run `node build.mjs`").toBe(
      true,
    );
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
    const external = /\b(?:src|href|action|poster|data)\s*=\s*["']?\s*(?:[a-z][a-z0-9+.-]*:)?\/\//gi;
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
    const content = meta![0].match(/\bcontent\s*=\s*"([^"]*)"/i);
    expect(content, "CSP meta has no content attribute").not.toBeNull();
    const directives = (content![1] ?? "").split(";").map((d) => d.trim());
    expect(directives).toContain("default-src 'none'");
    for (const d of directives) {
      expect(/^(connect|img|frame|font|media|object)-src\b/.test(d), `CSP allows ${d}`).toBe(false);
    }
  });
});
