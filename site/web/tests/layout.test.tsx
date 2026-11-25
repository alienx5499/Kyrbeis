import { readFileSync } from "node:fs";
// proves D2.2, D7.3, D13.1, D13.5, D15.6
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import RootLayout, { metadata } from "../src/app/layout.js";
import { NAV } from "../src/lib/nav.js";

const html = renderToStaticMarkup(
  <RootLayout>
    <p>page</p>
  </RootLayout>,
);
const head = /<head>(.*?)<\/head>/s.exec(html)?.[1] ?? "";
const htmlTag = /<html[^>]*>/.exec(html)?.[0] ?? "";

describe("site_layout", () => {
  it("puts the three font variable classes on <html>", () => {
    expect(htmlTag).toContain("stub-var--font-heading");
    expect(htmlTag).toContain("stub-var--font-body");
    expect(htmlTag).toContain("stub-var--font-mono");
  });

  it("puts the theme boot script first in <head> after meta tags", () => {
    // React hoists <meta> tags and image preload <link> tags to the start of <head>.
    expect(/^(?:<(?:meta|link)[^>]*>)*(<[a-z]+)/.exec(head)?.[1]).toBe("<script");
    expect(head).toContain("kyrbeis-theme");
  });

  it("renders the skip link before <main id=main>", () => {
    expect(html).toContain('<main id="main"');
    expect(html.indexOf('href="#main"')).toBeGreaterThan(-1);
    expect(html.indexOf('href="#main"')).toBeLessThan(html.indexOf('<main id="main"'));
  });

  it("declares favicons with colour-scheme media queries", () => {
    expect(metadata.icons).toEqual([
      { url: "/art/logo-mark-ink-256.png", media: "(prefers-color-scheme: light)" },
      { url: "/art/logo-mark-256.png", media: "(prefers-color-scheme: dark)" },
    ]);
  });

  it("renders one 40px header mark per theme", () => {
    const logos = [...html.matchAll(/<img[^>]*>/g)].map((m) => m[0]);
    const light = logos.find((l) => l.includes("kk-mark-ink")) ?? "";
    const dark = logos.find((l) => l.includes("kk-mark-dark")) ?? "";
    expect(decodeURIComponent(light)).toContain("header-mark-ink.png");
    expect(decodeURIComponent(dark)).toContain("header-mark.png");
    expect(dark).not.toContain("header-mark-ink");
    expect(light).toContain('height="40"');
    expect(dark).toContain('height="40"');
  });

  it("lists Home, Agent Witness, Invoice Trail and Be the DBA in the nav", () => {
    expect(NAV.map((n) => n.label)).toEqual([
      "Home",
      "Agent Witness",
      "Invoice Trail",
      "Be the DBA",
    ]);
    for (const n of NAV) expect(html).toContain(`>${n.label}</a>`);
  });
});

describe("navbar_mark_is_4x", () => {
  it("ships header marks at least 160px tall for the 40px slot", () => {
    for (const name of ["header-mark.png", "header-mark-ink.png"]) {
      const png = readFileSync(new URL(`../public/${name}`, import.meta.url));
      // PNG IHDR: height is the big-endian u32 at byte 20
      expect(png.readUInt32BE(20)).toBeGreaterThanOrEqual(160);
    }
  });
});
