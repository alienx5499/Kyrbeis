// The shared footer credits what Kyrbeis runs on, with real links, and its links animate like the rest.
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { baseCss } from "../src/css/base.js";
import { footerCss } from "../src/css/footer.js";
import { Footer } from "../src/footer/Footer.js";

const html = renderToStaticMarkup(<Footer />);

describe("footer built with", () => {
  it("lists each tool as a chip that opens its site in a new tab", () => {
    expect(html).toContain(">Built with<");
    for (const name of ["Kiro", "Rust", "Next.js", "Neon", "Render", "Vercel", "OpenTimestamps"]) {
      expect(html).toMatch(
        new RegExp(
          `class="kk-brand-chip"[^>]*target="_blank" rel="noopener noreferrer"[^>]*>(?:<svg[^>]*aria-hidden="true"[^>]*>.*?</svg>)?<span>${name.replace(".", "\\.")}</span>`,
        ),
      );
    }
  });

  it("shows every mark, in the brand colour where the brand has one", () => {
    expect(html.match(/class="kk-brand-chip"[^>]*><svg/g)).toHaveLength(7);
    expect(html).toMatch(/<rect[^>]*fill="#9046FF"/); // Kiro's purple tile
    expect(html).toContain('fill="#34D59A"'); // Neon green
    expect(html).toContain('fill="#F7931A"'); // Bitcoin orange
  });

  it("lines the footer up with the page's left edge", () => {
    expect(footerCss).toMatch(/\.kk-brand-list\{[^}]*justify-content:flex-start/);
    expect(footerCss).toMatch(/\.kk-footer-nav\{[^}]*justify-content:flex-start/);
    expect(footerCss).toMatch(/\.kk-footer-inner\{[^}]*max-width:68rem/);
  });

  it("links the source and the licence", () => {
    expect(html).toContain('href="https://github.com/alienx5499/Kyrbeis"');
    expect(html).toContain('href="https://github.com/alienx5499/Kyrbeis/blob/main/LICENSE"');
  });

  it("fills a chip on hover and draws the scribble under footer links", () => {
    expect(footerCss).toMatch(
      /\.kk-root \.kk-brand-chip:hover[^{]*\{[^}]*background:var\(--color-amber\)/,
    );
    expect(baseCss).toMatch(/\.kk-root \.kk-footer-link::after/);
  });
});
