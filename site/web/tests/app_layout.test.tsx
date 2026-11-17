import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import RootLayout from "../src/app/layout.js";

const html = renderToStaticMarkup(
  <RootLayout>
    <p>page</p>
  </RootLayout>,
);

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
