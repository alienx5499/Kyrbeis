// proves D7.2, D7.3, D7.4, D7.8, D15.3, D15.7, D16.1
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import RootLayout, { metadata } from "../src/app/layout.js";

const html = renderToStaticMarkup(
  <RootLayout>
    <p>page</p>
  </RootLayout>,
);
const head = /<head>(.*?)<\/head>/s.exec(html)?.[1] ?? "";

describe("layout_has_boot_header_and_main", () => {
  it("puts the theme boot script first in <head>", () => {
    // React hoists <meta> tags to the start of <head>; the script is the first other element.
    const first = /^(?:<meta[^>]*>)*(<[a-z]+)/.exec(head)?.[1];
    expect(first).toBe("<script");
    expect(head).toContain("kyrbeis-theme");
  });

  it("marks <html> with suppressHydrationWarning-safe markup and renders <main id=main>", () => {
    expect(html).toContain('<main id="main"');
    expect(html).toContain("<p>page</p>");
  });

  it("renders the skip link before the main element", () => {
    expect(html.indexOf('href="#main"')).toBeGreaterThan(-1);
    expect(html.indexOf('href="#main"')).toBeLessThan(html.indexOf('<main id="main"'));
  });

  it("renders one logo per theme, ink mark for light and plain mark for dark", () => {
    const logos = [...html.matchAll(/<img[^>]*>/g)].map((m) => m[0]);
    expect(logos).toHaveLength(2);
    const light = logos.find((l) => l.includes("kk-logo-light")) ?? "";
    const dark = logos.find((l) => l.includes("kk-logo-dark")) ?? "";
    expect(decodeURIComponent(light)).toContain("logo-mark-ink-32.png");
    expect(decodeURIComponent(dark)).toContain("logo-mark-32.png");
    expect(dark).not.toContain("logo-mark-ink");
  });

  it("lists only the links that have a target when no other app URL is set", () => {
    expect(html).toContain(">Invoices</a>");
    for (const label of ["Verify", "Be the DBA", "Agent Witness"]) {
      expect(html).not.toContain(`>${label}</a>`);
    }
  });

  it("declares favicons with colour-scheme media queries", () => {
    const icons = metadata.icons as { url: string; media: string }[];
    expect(icons).toEqual([
      { url: "/art/logo-mark-ink-32.png", media: "(prefers-color-scheme: light)" },
      { url: "/art/logo-mark-32.png", media: "(prefers-color-scheme: dark)" },
    ]);
  });
});
