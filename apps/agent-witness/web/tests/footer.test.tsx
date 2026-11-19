import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { NAV } from "../../../../site/web/src/lib/nav.js";
import RootLayout from "../src/app/layout.js";

const html = renderToStaticMarkup(
  <RootLayout>
    <p>page</p>
  </RootLayout>,
);
const SOURCE = "https://github.com/alienx5499/Kyrbeis";
const footer = /<footer[^>]*>.*?<\/footer>/s.exec(html)?.[0] ?? "";

// proves N11
describe("footer_on_every_app", () => {
  it("agent witness layout renders a footer landmark after the page content", () => {
    expect(footer).not.toBe("");
    expect(html.indexOf("<p>page</p>")).toBeLessThan(html.indexOf("<footer"));
  });
});

// proves N11
describe("footer_links_resolve", () => {
  const hrefs = [...footer.matchAll(/href="([^"]*)"/g)].map((m) => m[1] ?? "");

  it("links to the source at the exact GitHub URL", () => {
    expect(hrefs).toContain(SOURCE);
  });

  it("every internal link points at a path that exists in the site nav.ts", () => {
    const internal = hrefs.filter((h) => h.startsWith("/"));
    expect(internal.length).toBeGreaterThanOrEqual(1); // the header logo is the way home
    const known = NAV.map((n) => n.href);
    for (const h of internal) expect(known).toContain(h.split("#")[0]);
  });
});
