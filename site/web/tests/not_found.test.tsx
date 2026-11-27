// proves D13.8, D15.4
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import NotFound from "../src/app/not-found.js";

const html = renderToStaticMarkup(<NotFound />);

describe("site_not_found", () => {
  it("shows the 404 text, then the not-found Plate after it in DOM order", () => {
    const text = html.indexOf("404");
    const plate = html.indexOf("kk-plate");
    expect(text).toBeGreaterThan(-1);
    expect(plate).toBeGreaterThan(text);
    expect(html.indexOf("not-found.webp")).toBeGreaterThan(text);
  });

  it("anchors the Plate to the bottom with a class", () => {
    expect(html).toMatch(/class="[^"]*kk-notfound-art[^"]*"/);
    expect(html.indexOf("kk-notfound-art")).toBeLessThan(html.indexOf("kk-plate"));
    expect(html.indexOf("kk-notfound-art")).toBeGreaterThan(html.indexOf("404"));
  });

  it("links back home", () => {
    expect(html).toMatch(/<a[^>]*href="\/"[^>]*>[^<]*home[^<]*<\/a>/i);
    expect(html).toContain("This page wandered off into the fog.");
    expect(html).toContain("Head back to the home page");
  });

  it("has no inline style object except next/image's own, and no em dash", () => {
    const withoutImg = html.replace(/<img[^>]*>/g, "");
    expect(withoutImg).not.toMatch(/style=/);
    expect(html).not.toContain("\u2014");
  });

  it("styles the bottom anchor in the Kit", () => {
    const css = readFileSync(
      join(import.meta.dirname, "../../../skeleton/packages/console-kit/src/css/layout.ts"),
      "utf8",
    );
    expect(css).toMatch(/\.kk-notfound-art\{[^}]*margin-top:auto/);
  });
});
