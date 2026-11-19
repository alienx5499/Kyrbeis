import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { AppShell } from "../src/index.js";

const html = renderToStaticMarkup(
  <AppShell assetBase="/zone" header={<header data-h="1">h</header>}>
    <p>page</p>
  </AppShell>,
);

describe("AppShell", () => {
  it("renders the header before main#main, which holds the page", () => {
    expect(html.indexOf('data-h="1"')).toBeGreaterThan(-1);
    expect(html.indexOf('data-h="1"')).toBeLessThan(html.indexOf('<main id="main"'));
    expect(html).toMatch(/<main id="main" class="kk-page kk-main"><p>page<\/p><\/main>/);
  });

  it("loads loader art from the zone's asset base and renders the footer", () => {
    expect(html).toContain("/zone/logo/");
    expect(html).toContain("<footer");
  });
});
