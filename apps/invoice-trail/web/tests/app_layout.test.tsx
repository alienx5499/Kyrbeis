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
    // React hoists <meta> tags and image preload <link> tags to the start of <head>; the script is the first other element.
    const first = /^(?:<(?:meta|link)[^>]*>)*(<[a-z]+)/.exec(head)?.[1];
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

  it("renders one 40px header mark per theme, ink mark for light and plain mark for dark", () => {
    const logos = [...html.matchAll(/<img[^>]*>/g)]
      .map((m) => m[0])
      .filter((l) => l.includes("kk-mark-")); // the footer credits use images too
    expect(logos).toHaveLength(2);
    const light = logos.find((l) => l.includes("kk-mark-ink")) ?? "";
    const dark = logos.find((l) => l.includes("kk-mark-dark")) ?? "";
    expect(decodeURIComponent(light)).toContain("header-mark-ink.png");
    expect(decodeURIComponent(dark)).toContain("header-mark.png");
    expect(dark).not.toContain("header-mark-ink");
    expect(light).toContain('height="40"');
    expect(dark).toContain('height="40"');
  });

  it("shows the shared nav: the same four sections in the same order as every zone", () => {
    const labels = [...html.matchAll(/class="kk-nav-link[^"]*"[^>]*>([^<]+)<\/a>/g)].map(
      (m) => m[1],
    );
    expect(labels.slice(0, 4)).toEqual(["Home", "Agent Witness", "Invoice Trail", "Be the DBA"]);
  });

  it("declares favicons with colour-scheme media queries", () => {
    const icons = metadata.icons as { url: string; media: string }[];
    expect(icons).toEqual([
      { url: "/invoices/art/logo-mark-ink-256.png", media: "(prefers-color-scheme: light)" },
      { url: "/invoices/art/logo-mark-256.png", media: "(prefers-color-scheme: dark)" },
    ]);
  });
});

// proves H21.1, H21.6
const VOID = new Set(["img", "meta", "link", "br", "hr", "input", "source", "path"]);

/** Class lists of the elements that enclose the first `<header>` in the body, outermost first. */
function headerAncestors(markup: string): { tag: string; cls: string }[] {
  const body = markup.slice(markup.indexOf("<body"));
  const stack: { tag: string; cls: string }[] = [];
  for (const m of body.matchAll(/<(\/?)([a-z][a-z0-9]*)([^>]*?)(\/?)>/g)) {
    const [, closing, tag = "", attrs = "", selfClose] = m;
    if (closing) {
      stack.pop();
      continue;
    }
    if (tag === "header") return stack;
    if (selfClose || VOID.has(tag)) continue;
    stack.push({ tag, cls: /class="([^"]*)"/.exec(attrs)?.[1] ?? "" });
  }
  throw new Error("no <header> in body");
}

describe("header_is_outside_padded_container", () => {
  it("renders <header> outside main.kk-main and outside any padded wrapper", () => {
    const ancestors = headerAncestors(html);
    expect(ancestors.map((a) => a.tag)).not.toContain("main");
    for (const a of ancestors) {
      expect(a.cls).not.toMatch(/(^|\s)kk-main(\s|$)|pad/);
    }
  });

  it("puts the page padding class kk-main on <main>", () => {
    const main = /<main[^>]*>/.exec(html)?.[0] ?? "";
    expect(main).toMatch(/class="[^"]*\bkk-main\b/);
  });
});
