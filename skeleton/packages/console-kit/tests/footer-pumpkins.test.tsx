// @vitest-environment jsdom
// The footer's glowing pumpkin cluster from the film: decorative, per zone, faces flicker unless motion is reduced.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { act, cleanup, render } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { footerCss } from "../src/css/footer.js";
import { Footer } from "../src/footer/Footer.js";
import { FooterPumpkins, PUMPKINS } from "../src/footer/FooterPumpkins.js";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..");

function stubMedia(reduce: boolean): void {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: reduce && query.includes("reduce"),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));
}

const faces = (c: HTMLElement) =>
  [...c.querySelectorAll<HTMLImageElement>("img.kk-pumpkin-face")].map((f) => f.style.opacity);

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("footer pumpkins", () => {
  it("renders five pumpkins, each a dark image with its lit face, from the zone's art folder", () => {
    const html = renderToStaticMarkup(<FooterPumpkins assetBase="/witness" />);
    expect(html.match(/class="kk-pumpkin"/g)).toHaveLength(5);
    for (let i = 0; i < 5; i++) {
      expect(html).toMatch(
        new RegExp(`<img[^>]*src="/witness/art/pumpkins/pk${i}-dark.png"[^>]*alt=""`),
      );
      expect(html).toMatch(
        new RegExp(
          `<img[^>]*class="kk-pumpkin-face"[^>]*src="/witness/art/pumpkins/pk${i}-lit.png"[^>]*alt=""`,
        ),
      );
    }
  });

  it("puts a dark carved hole under each face, between the body and the lit face", () => {
    const html = renderToStaticMarkup(<FooterPumpkins assetBase="/z" />);
    for (let i = 0; i < 5; i++) {
      expect(html).toMatch(
        new RegExp(
          `pk${i}-dark\\.png"[^>]*/><img[^>]*class="kk-pk-hole"[^>]*src="/z/art/pumpkins/pk${i}-hole\\.png"[^>]*/><img[^>]*class="kk-pumpkin-face"`,
        ),
      );
    }
  });

  it("is decorative and starts with faces lit before hydration", () => {
    const html = renderToStaticMarkup(<FooterPumpkins assetBase="" />);
    expect(html).toMatch(/^<div[^>]*class="kk-footer-pumpkins"[^>]*aria-hidden="true"/);
    expect(html.match(/class="kk-pumpkin-face"[^>]*style="opacity:0.95"/g)).toHaveLength(5);
  });

  it("keeps the film's relative widths with the tallest pumpkin 96px high, from 2x files", () => {
    const tall = Math.max(...PUMPKINS.map((p) => p.height / 2));
    expect(Math.round(tall)).toBe(96);
    const html = renderToStaticMarkup(<FooterPumpkins assetBase="" />);
    expect(html).toContain('style="width:calc(203px * var(--kk-pk-scale))"');
    const ratio = PUMPKINS.map((p) => p.width / PUMPKINS[3].width);
    [86, 76, 54, 114, 90].forEach((w, i) => {
      expect(ratio[i]).toBeCloseTo(w / 114, 1);
    });
  });

  it("flickers each face on its own pattern and clears its timers on unmount", () => {
    vi.useFakeTimers();
    stubMedia(false);
    const { container, unmount } = render(<FooterPumpkins assetBase="" />);
    const seen = new Set<string>();
    for (let k = 0; k < 40; k++) {
      act(() => vi.advanceTimersByTime(97));
      seen.add(faces(container).join());
    }
    expect(seen.size).toBeGreaterThan(10);
    expect(new Set(faces(container)).size).toBeGreaterThan(1);
    expect(vi.getTimerCount()).toBeGreaterThan(0);
    unmount();
    expect(vi.getTimerCount()).toBe(0);
  });

  it("keeps faces lit and still with reduced motion", () => {
    vi.useFakeTimers();
    stubMedia(true);
    const { container } = render(<FooterPumpkins assetBase="" />);
    act(() => vi.advanceTimersByTime(5000));
    expect(faces(container)).toEqual(Array(5).fill("0.95"));
    expect(vi.getTimerCount()).toBe(0);
  });

  it("sits in the footer, using the zone's asset base", () => {
    const html = renderToStaticMarkup(<Footer assetBase="/invoices" />);
    expect(html).toContain('class="kk-footer-pumpkins"');
    expect(html).toContain('src="/invoices/art/pumpkins/pk0-dark.png"');
  });

  it("ships every pumpkin image at its listed size in all three zones", () => {
    for (const web of ["site/web", "apps/agent-witness/web", "apps/invoice-trail/web"]) {
      for (const p of PUMPKINS) {
        for (const kind of ["dark", "hole", "lit"]) {
          const b = readFileSync(
            join(ROOT, web, "public", "art", "pumpkins", `pk${p.n}-${kind}.png`),
          );
          expect(
            { w: b.readUInt32BE(16), h: b.readUInt32BE(20) },
            `${web} pk${p.n}-${kind}`,
          ).toEqual({
            w: p.width,
            h: p.height,
          });
        }
      }
    }
  });

  it("sits on the footer's top border at the content's right edge, never catching the pointer", () => {
    expect(footerCss).toMatch(/\.kk-footer\{[^}]*position:relative/);
    expect(footerCss).toMatch(
      /\.kk-footer-pumpkins\{[^}]*position:absolute;bottom:calc\(100% \+ 1\.5px\);right:calc\(var\(--space-4\) \+ max\(0px, \(100% - 2 \* var\(--space-4\) - 68rem\) \/ 2\)\)/,
    );
    expect(footerCss).toMatch(/\.kk-footer-pumpkins\{[^}]*pointer-events:none/);
    const html = renderToStaticMarkup(<Footer />);
    expect(html).toMatch(/<footer class="kk-footer"><div class="kk-footer-pumpkins"/);
  });

  it("leaves room above the footer for the tallest pumpkin, 96px on desktop and 64px on phones", () => {
    const tallest = Math.max(...PUMPKINS.map((p) => p.height));
    expect(footerCss).toMatch(
      new RegExp(
        `\\.kk-footer\\{[^}]*--kk-pk-scale:0\\.5;margin-top:calc\\(var\\(--space-5\\) \\+ ${tallest}px \\* var\\(--kk-pk-scale\\)\\)`,
      ),
    );
    expect(footerCss).toMatch(/@media \(max-width: ?640px\)\{\.kk-footer\{--kk-pk-scale:0\.3333\}/);
  });
});
