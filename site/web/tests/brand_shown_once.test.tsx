// proves H15.1
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import RootLayout from "../src/app/layout.js";

/** The words a visitor reads in a piece of markup: tags dropped (alt text is not text). */
function readable(html: string): string {
  return html.replace(/<[^>]*>/g, " ");
}

function count(text: string, word: string): number {
  return text.split(word).length - 1;
}

const html = renderToStaticMarkup(
  <RootLayout>
    <p>page</p>
  </RootLayout>,
);
const header = /<header[^>]*>.*?<\/header>/s.exec(html)?.[0] ?? "";

describe("brand_shown_once", () => {
  it("finds the header to read", () => {
    expect(header.length).toBeGreaterThan(0);
  });

  it("shows the brand once in the header, with no repeated app name", () => {
    expect(count(readable(header), "Kyrbeis")).toBe(1);
  });

  it("negative: the counter sees a brand that is repeated", () => {
    const doubled = '<header><span class="a">Kyrbeis</span><span class="b">Kyrbeis</span></header>';
    expect(count(readable(doubled), "Kyrbeis")).toBe(2);
  });
});
