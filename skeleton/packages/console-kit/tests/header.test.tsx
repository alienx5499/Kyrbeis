// proves D7.1, D7.2, D7.4, D7.5, D7.9, D15.3, D16.2
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { SiteHeader } from "../src/index.js";
import { styles } from "../src/styles.js";
import { ruleBody } from "./support/css.js";

const NAV = [
  { label: "Record", href: "/" },
  { label: "Verify", href: "/verify" },
];

function html(extra: Partial<Parameters<typeof SiteHeader>[0]> = {}) {
  return renderToStaticMarkup(
    <SiteHeader app="Agent Witness" logo={<i data-testid="logo" />} nav={NAV} {...extra} />,
  );
}

describe("SiteHeader", () => {
  it("renders the skip link as the first child of the header", () => {
    const out = html();
    // Image preload links may come before the header; the skip link is still its first child.
    expect(out).toContain('<header class="kk-header"><a class="kk-skip" href="#main">');
  });

  it("is sticky through the kk-header class and the stylesheet", () => {
    expect(html()).toContain('class="kk-header"');
    const header = ruleBody(styles, ".kk-header");
    expect(header).toMatch(/position:sticky/);
    expect(header).toMatch(/min-height:56px/);
    expect(header).toMatch(/1\.5px solid/);
  });

  it("shows the logo slot, Kyrbeis and the app name", () => {
    const out = html();
    expect(out).toContain('data-testid="logo"');
    expect(out).toContain("Kyrbeis");
    expect(out).toContain("Agent Witness");
  });

  it("lists every nav link in a nav, in a wide row and a details menu", () => {
    const out = html();
    expect(out).toContain("<nav");
    expect(out).toContain("<details");
    expect(out).toContain("<summary");
    expect(out.match(/href="\/verify"/g)?.length).toBe(2);
  });

  it("marks only the current page with aria-current and the wavy class", () => {
    const out = html({ current: "/verify" });
    expect(out.match(/aria-current="page"/g)?.length).toBe(2);
    expect(out).toMatch(/<a class="kk-nav-link kk-current" href="\/verify" aria-current="page">/);
    expect(out).toMatch(/<a class="kk-nav-link" href="\/">/);
    expect(ruleBody(styles, ".kk-root .kk-nav-link.kk-current")).toMatch(
      /text-decoration-style:wavy/,
    );
  });

  // proves D7.1, D15.3
  it("header_fits_320", () => {
    const rule = ruleBody(styles, ".kk-header");
    expect(rule).not.toMatch(/(^|;)height:/);
    expect(rule).toMatch(/min-height:56px/);
    expect(rule).toMatch(/flex-wrap:wrap/);
    const narrow =
      /@media \(max-width:\s*639px\)\{(.*)\}/.exec(
        styles.split("\n").find((l) => l.includes("@media (max-width: 639px){.kk-nav")) ?? "",
      )?.[1] ?? "";
    expect(narrow).toMatch(/\.kk-header-theme\{display:none\}/);
    const out = html();
    const menu = /<details[\s\S]*<\/details>/.exec(out)?.[0] ?? "";
    expect(menu).toMatch(/aria-label="Switch to (night|day) theme"/);
    expect(out.replace(menu, "").match(/aria-label="Switch to (night|day) theme"/g)?.length).toBe(
      1,
    );
    expect(out).toContain('<div class="kk-header-theme">');
  });

  // proves D7.4, D2
  it("nav_links_not_blue_or_underlined_except_current", () => {
    const body = (sel: string) => ruleBody(styles, sel);
    // Scoped under .kk-root so they outrank `.kk-root a` (blue, underlined).
    const link = body(".kk-root .kk-nav-link");
    expect(link).toMatch(/(^|;)color:var\(--color-text\)/);
    expect(link).toMatch(/text-decoration:none/);
    expect(body(".kk-root .kk-nav-link:hover")).not.toMatch(/wavy/);
    const here = body(".kk-root .kk-nav-link.kk-current");
    expect(here).toMatch(/text-decoration-style:wavy/);
    expect(styles.match(/wavy/g)?.length).toBe(1);
    // Skip link: defined once, scoped.
    expect(styles.match(/\.kk-skip\{/g)?.length).toBe(1);
    expect(body(".kk-root .kk-skip")).toMatch(/color:var\(--color-text\)/);
    // hidden by a clip, not parked above the page, so overscroll never reveals it
    expect(body(".kk-root .kk-skip")).toMatch(/clip-path:inset\(50%\)/);
    expect(body(".kk-root .kk-skip")).not.toMatch(/top:-/);
    // Button-styled links keep their own colour and no underline.
    const btn = body(".kk-root .kk-btn");
    expect(btn).toMatch(/color:var\(--color-text\)/);
    expect(btn).toMatch(/text-decoration:none/);
  });

  it("marks nothing when current is absent", () => {
    expect(html()).not.toContain("aria-current");
  });

  it("collapses the nav under 640px", () => {
    expect(styles).toMatch(/@media \(max-width:\s*639px\)/);
  });

  it("links the brand to the site home and the app name to the app home", () => {
    expect(html()).toContain('<a class="kk-header-home" href="/" aria-label="Kyrbeis home">');
    const app = html({ app: "Agent Witness", assetBase: "/witness" });
    expect(app).toContain('<a class="kk-header-app" href="/witness/">Agent Witness</a>');
  });

  it("includes the theme switch", () => {
    expect(html()).toContain('aria-label="Switch to night theme"');
  });

  it("has an empty decor slot by default and renders it when given", () => {
    expect(html()).toMatch(/<div class="kk-header-decor"><\/div>/);
    expect(html({ decor: <b>spark</b> })).toContain(
      '<div class="kk-header-decor"><b>spark</b></div>',
    );
  });

  it("uses no inline style", () => {
    expect(html({ current: "/" })).not.toContain("style=");
  });
});
