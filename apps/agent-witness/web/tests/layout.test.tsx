// @vitest-environment jsdom
// Test for the 320 px layout in both themes (task 13.1; proves W9.9).
//
// jsdom has no layout engine, so the 320 px check is static: no width, min-width or
// max-width over 320 px in the layout source or in the rendered inline styles.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { type ThemeName, ThemeScope } from "@kyrbeis/console-kit";
import { cleanup, render } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it } from "vitest";
import RootLayout from "../src/app/layout.js";
import { HomeView } from "../src/components/home/HomeView.js";
import type { HomeData } from "../src/lib/home.js";
import { detailWith, longPath } from "./support/fixtures.js";

afterEach(cleanup);

const VIEWPORT = 320;
const SRC = join(import.meta.dirname, "..", "src");

function sourceFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    if (e.isDirectory()) return e.name === "lib" ? [] : sourceFiles(p);
    return /\.(tsx|css)$/.test(e.name) ? [p] : [];
  });
}

/** Fixed pixel widths in a source or style string that exceed the viewport. */
function oversizedWidths(text: string): string[] {
  const hits: string[] = [];
  text = text.replace(/\(\s*(?:min|max)-width\s*:[^)]*\)/g, "");
  const re =
    /\b(?:min-|max-)?width\s*["']?\s*[:=]\s*["']?\{?\s*["']?(\d+(?:\.\d+)?)\s*(px|rem|em)?/gi;
  for (const m of text.matchAll(re)) {
    const n = Number(m[1]);
    const px =
      m[2] === "rem" || m[2] === "em" ? n * 16 : m[2] === "px" || m[2] === undefined ? n : 0;
    if (px > VIEWPORT) hits.push(m[0]);
  }
  return hits;
}

describe("layout_fits_320px_both_themes", () => {
  it("sets no fixed width over 320 px in the layout source", () => {
    const files = sourceFiles(SRC);
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) {
      expect(oversizedWidths(readFileSync(file, "utf8")), file).toEqual([]);
    }
  });

  it("layout.tsx has no inline style objects and no duplicate h1", () => {
    const layout = readFileSync(join(SRC, "app", "layout.tsx"), "utf8");
    expect(layout).not.toContain("style={");
    expect(layout).not.toContain("<h1");
  });

  it("layout.tsx applies the console-kit ThemeScope", () => {
    const html = renderToStaticMarkup(<RootLayout>x</RootLayout>);
    expect(html).toContain('<div class="kk-root" data-theme="system">');
  });

  for (const theme of ["light", "dark"] as ThemeName[]) {
    it(`renders the home page in the ${theme} theme with no inline widths`, () => {
      const data: HomeData = {
        stats: { sessions: 1, actions: 1, capped: false, lastBlock: null },
        chips: [
          {
            id: "s1",
            startedAt: "2026-01-01T10:00:00Z",
            stoppedAt: null,
            mark: "waiting",
            actionIds: ["a1"],
          },
        ],
        olderIds: [],
        selected: {
          sessionId: "s1",
          actions: [
            {
              id: "a1",
              tool: "write",
              path: longPath,
              pathKind: "path",
              at: "2026-01-01T10:00:00Z",
              status: "ok",
            },
          ],
          nextOffset: null,
        },
        detail: detailWith(),
      };
      const { container } = render(
        <ThemeScope theme={theme}>
          <HomeView data={data} />
        </ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(container.textContent).toContain(longPath);
      expect(container.querySelectorAll(":not(img)[style]")).toHaveLength(0);
    });
  }
});
