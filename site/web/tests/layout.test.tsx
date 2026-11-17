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
    expect(/^(?:<meta[^>]*>)*(<[a-z]+)/.exec(head)?.[1]).toBe("<script");
    expect(head).toContain("kyrbeis-theme");
  });

  it("renders the skip link before <main id=main>", () => {
    expect(html).toContain('<main id="main"');
    expect(html.indexOf('href="#main"')).toBeGreaterThan(-1);
    expect(html.indexOf('href="#main"')).toBeLessThan(html.indexOf('<main id="main"'));
  });

  it("declares favicons with colour-scheme media queries", () => {
    expect(metadata.icons).toEqual([
      { url: "/art/logo-mark-ink-32.png", media: "(prefers-color-scheme: light)" },
      { url: "/art/logo-mark-32.png", media: "(prefers-color-scheme: dark)" },
    ]);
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
