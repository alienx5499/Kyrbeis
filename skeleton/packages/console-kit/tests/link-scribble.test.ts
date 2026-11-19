// Text and nav links draw a hand-drawn underline on hover; the brand never looks like a text link.
import { describe, expect, it } from "vitest";
import { baseCss } from "../src/css/base.js";
import { headerCss } from "../src/css/header.js";
import { motionCss } from "../src/css/motion.js";

describe("link scribble", () => {
  it("draws a masked scribble under plain and nav links, revealed on hover and focus", () => {
    expect(baseCss).toMatch(
      /a:not\(\[class\]\)::after,\.kk-root \.kk-nav \.kk-nav-link::after[^{]*\{[^}]*mask:/,
    );
    expect(motionCss).toMatch(/a:not\(\[class\]\):hover::after/);
    expect(motionCss).toMatch(/:focus-visible::after/);
    expect(motionCss).toMatch(/clip-path:inset\(0 100% 0 0\)/);
  });

  it("keeps the brand and app name in the text colour, never blue or underlined", () => {
    // scoped under .kk-root so they outrank `.kk-root a` (blue, underlined)
    expect(headerCss).toMatch(
      /\.kk-root \.kk-header-home\{[^}]*color:inherit;text-decoration:none/,
    );
    expect(headerCss).toMatch(/\.kk-root \.kk-header-app\{color:inherit;text-decoration:none/);
    expect(headerCss).not.toMatch(/\.kk-header-(app|home)[^{]*:hover[^{]*\{[^}]*underline/);
  });
});

describe("page frame", () => {
  it("keeps the footer below the fold while page content streams in", () => {
    expect(baseCss).toMatch(/\.kk-main\{[^}]*min-height:calc\(100svh - 56px\)/);
  });
});
