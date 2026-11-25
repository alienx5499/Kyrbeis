// The shared footer credits what Kyrbeis runs on, with real links, and its links animate like the rest.

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { baseCss } from "../src/css/base.js";
import { footerCss } from "../src/css/footer.js";
import { BUILT_WITH } from "../src/footer/brands.js";
import { Footer } from "../src/footer/Footer.js";

const html = renderToStaticMarkup(<Footer />);
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..");

// The README's logo strip, left to right.
const README_ORDER = [
  "Kiro",
  "Kiro Crew",
  "Rust",
  "Next.js",
  "PostgreSQL",
  "Neon",
  "Render",
  "Vercel",
  "OpenTimestamps",
  "Bitcoin",
  "GitHub",
  "MCP",
];

describe("footer built with", () => {
  it("credits the same twelve tools as the README logo strip, in its order", () => {
    expect(BUILT_WITH.map((b) => b.name)).toEqual(README_ORDER);
    const readme = readFileSync(join(ROOT, "README.md"), "utf8");
    const strip = readme.match(/alt="Built with ([^"]+)"/)?.[1] ?? "";
    expect(strip.split(/, | and /)).toEqual(README_ORDER);
    // every tool also has its row in the tools table
    const table = readme.slice(readme.indexOf("## Tools and where they are used"));
    for (const name of README_ORDER) expect(table, name).toContain(`alt="${name} logo"`);
  });

  it("gives every tool a mark and an https link to its official site", () => {
    const hosts: Record<string, string> = {
      "Kiro Crew": "kiro.dev",
      MCP: "modelcontextprotocol.io",
      PostgreSQL: "www.postgresql.org",
      Bitcoin: "bitcoin.org",
      GitHub: "github.com",
    };
    for (const b of BUILT_WITH) {
      expect(b.path ?? b.shapes ?? b.image, `${b.name} mark`).toBeDefined();
      const url = new URL(b.href);
      expect(url.protocol, b.name).toBe("https:");
      if (hosts[b.name] !== undefined) expect(url.host, b.name).toBe(hosts[b.name]);
      expect(b.use.length, `${b.name} tooltip`).toBeGreaterThan(0);
    }
  });

  it("serves raster marks from the zone's own public folder", () => {
    for (const b of BUILT_WITH.filter((x) => x.image !== undefined)) {
      for (const web of ["site/web", "apps/agent-witness/web", "apps/invoice-trail/web"]) {
        expect(() => readFileSync(join(ROOT, web, "public", b.image as string))).not.toThrow();
      }
      const zoned = renderToStaticMarkup(<Footer assetBase="/witness" />);
      expect(zoned).toMatch(
        new RegExp(`<img[^>]*src="/witness/${b.image}"[^>]*width="16"[^>]*height="16"[^>]*alt=""`),
      );
    }
  });

  it("lists each tool as a chip that opens its site in a new tab", () => {
    expect(html).toContain(">Built with<");
    for (const name of README_ORDER) {
      expect(html).toMatch(
        new RegExp(
          `class="kk-brand-chip"[^>]*target="_blank" rel="noopener noreferrer"[^>]*>(?:<svg[^>]*aria-hidden="true"[^>]*>.*?</svg>|<img[^>]*alt=""/>)<span>${name.replace(".", "\\.")}</span>`,
        ),
      );
    }
  });

  it("shows every mark, in the brand colour where the brand has one", () => {
    expect(html.match(/class="kk-brand-chip"[^>]*><svg/g)).toHaveLength(10);
    expect(html.match(/class="kk-brand-chip"[^>]*><img/g)).toHaveLength(2); // Kiro Crew, OpenTimestamps
    expect(html).toContain('fill="#4169E1"'); // PostgreSQL blue
    expect(html).toMatch(/<rect[^>]*fill="#9046FF"/); // Kiro's purple tile
    expect(html).toContain('fill="#34D59A"'); // Neon green
    expect(html).toContain('fill="#F7931A"'); // Bitcoin orange
  });

  it("lines the footer up with the page's left edge", () => {
    expect(footerCss).toMatch(/\.kk-built-with\{[^}]*justify-items:start/);
    expect(footerCss).toMatch(/\.kk-footer-nav\{[^}]*justify-content:flex-start/);
    expect(footerCss).toMatch(/\.kk-footer-inner\{[^}]*max-width:68rem/);
  });

  it("sets the chips in two tight rows of six, in README logo strip order, as one list", () => {
    const rows = [...html.matchAll(/<ul class="kk-brand-row">(.*?)<\/ul>/g)].map((m) =>
      [...(m[1] ?? "").matchAll(/<span>([^<]+)<\/span>/g)].map((n) => n[1]),
    );
    expect(rows).toEqual([README_ORDER.slice(0, 6), README_ORDER.slice(6)]);
    expect(html.match(/<ul class="kk-brand-list">/g)).toHaveLength(1);
    expect(footerCss).not.toContain("grid-template-columns");
    expect(footerCss).toMatch(
      /\.kk-brand-row\{display:flex;flex-wrap:wrap;justify-content:flex-start;gap:var\(--space-2\)/,
    );
    expect(footerCss).toMatch(
      /\.kk-brand-list\{display:flex;flex-direction:column;[^}]*gap:var\(--space-2\)/,
    );
    expect(footerCss).toMatch(/\.kk-root \.kk-brand-chip\{display:inline-flex;align-items:center;/);
  });

  it("links the source and the licence", () => {
    expect(html).toContain('href="https://github.com/alienx5499/Kyrbeis"');
    expect(html).toContain('href="https://github.com/alienx5499/Kyrbeis/blob/main/LICENSE"');
  });

  it("fills a chip on hover and draws the scribble under footer links", () => {
    expect(footerCss).toMatch(
      /\.kk-root \.kk-brand-chip:hover[^{]*\{[^}]*background:var\(--color-amber\)/,
    );
    expect(baseCss).toMatch(/\.kk-root \.kk-footer-link::after/);
  });
});

it("gives every tool its own mark, never a borrowed one", () => {
  const marks = BUILT_WITH.map((b) => b.path ?? b.image ?? JSON.stringify(b.shapes));
  expect(new Set(marks).size).toBe(marks.length);
});

it("lifts the dark PostgreSQL blue to the text colour in dark mode only", () => {
  const html = renderToStaticMarkup(<Footer />);
  expect(html).toMatch(/<path[^>]*class="kk-mark-lift"[^>]*fill="#4169E1"/);
  expect(footerCss).toContain('[data-theme="dark"] .kk-mark-lift{fill:currentColor}');
  expect(footerCss).toContain(
    '@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-mark-lift{fill:currentColor}}',
  );
});
