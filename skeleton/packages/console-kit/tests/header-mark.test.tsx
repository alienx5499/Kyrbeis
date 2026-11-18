// proves N4
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { SiteHeader } from "../src/index.js";
import { styles } from "../src/styles.js";

const NAV = [{ label: "Record", href: "/" }];

function imgs(markup: string): string[] {
  return markup.match(/<img\b[^>]*>/g) ?? [];
}

describe("SiteHeader mark", () => {
  it("header_uses_crisp_mark_at_40px", () => {
    const out = renderToStaticMarkup(<SiteHeader app="Agent Witness" logo={null} nav={NAV} />);
    const tags = imgs(out);
    const dark = tags.find((t) => /src="[^"]*header-mark\.png"/.test(t));
    const ink = tags.find((t) => /src="[^"]*header-mark-ink\.png"/.test(t));
    expect(dark, "dark-theme header-mark.png <img>").toBeDefined();
    expect(ink, "light-theme header-mark-ink.png <img>").toBeDefined();
    for (const tag of [dark, ink]) {
      expect(tag).toMatch(/height="40"/);
      expect(tag).toMatch(/class="[^"]*kk-mark-/);
    }
    // One image is hidden per theme by CSS, so the swap has no flash.
    expect(styles).toMatch(/\[data-theme="?dark"?\][^{}]*\.kk-mark-ink[^{}]*\{[^}]*display:none/);
    expect(styles).toMatch(/\[data-theme="?light"?\][^{}]*\.kk-mark-dark[^{}]*\{[^}]*display:none/);
  });
});
