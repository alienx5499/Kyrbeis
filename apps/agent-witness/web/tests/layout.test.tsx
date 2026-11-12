// @vitest-environment jsdom
// Test for the 320 px layout in both themes (task 13.1; proves W9.9).
//
// Component interfaces this test relies on (13.2 must implement them):
//   src/components/Timeline.tsx   as in timeline.test.tsx
//   Timeline must be rendered inside console-kit ThemeScope (data-theme="light" | "dark");
//   src/app/layout.tsx wraps its children in ThemeScope.
//   Every session-row and action-row element sets inline style minWidth 0 and
//   overflowWrap "anywhere" (or "break-word") so long paths wrap instead of widening.
// jsdom has no layout engine, so the 320 px check is static: no width, min-width or
// max-width over 320 px in the layout source or in the rendered inline styles.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { cleanup, render, screen } from "@testing-library/react";
import { ThemeScope, type ThemeName } from "@kyrbeis/console-kit";
import { afterEach, describe, expect, it } from "vitest";
import { Timeline } from "../src/components/Timeline.js";
import { filledTimeline, longPath } from "./support/fixtures.js";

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
  const re = /\b(?:min-|max-)?width\s*["']?\s*[:=]\s*["']?\{?\s*["']?(\d+(?:\.\d+)?)\s*(px|rem|em)?/gi;
  for (const m of text.matchAll(re)) {
    const n = Number(m[1]);
    const px = m[2] === "rem" || m[2] === "em" ? n * 16 : m[2] === "px" || m[2] === undefined ? n : 0;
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

  it("layout.tsx applies the console-kit ThemeScope", () => {
    const layout = readFileSync(join(SRC, "app", "layout.tsx"), "utf8");
    expect(layout).toContain("ThemeScope");
  });

  for (const theme of ["light", "dark"] as ThemeName[]) {
    it(`renders in the ${theme} theme with wrapping rows and no wide inline widths`, async () => {
      const base = await filledTimeline();
      const first = base.sessions[0];
      const action = first?.actions[0];
      if (first === undefined || action === undefined) throw new Error("fixture");
      const timeline = {
        sessions: [{ ...first, actions: [{ ...action, path: longPath }, ...first.actions.slice(1)] }],
      };
      const { container } = render(
        <ThemeScope theme={theme}>
          <Timeline result={{ kind: "filled", timeline }} />
        </ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(screen.getAllByTestId("action-row")[0]?.textContent).toContain(longPath);

      const rows = [...screen.getAllByTestId("session-row"), ...screen.getAllByTestId("action-row")];
      for (const row of rows) {
        expect(parseFloat(row.style.minWidth)).toBe(0);
        expect(["anywhere", "break-word"]).toContain(row.style.overflowWrap);
      }
      for (const el of container.querySelectorAll<HTMLElement>("[style]")) {
        expect(oversizedWidths(el.getAttribute("style") ?? ""), el.outerHTML).toEqual([]);
      }
    });
  }
});
