// @vitest-environment jsdom
// Test for the 320 px layout in both themes (task 15.1; proves I14.6, I14.7).
//
// Component API this test relies on (tasks 15.2 and 15.3 must implement it):
//   src/components/{InvoiceList,InvoiceDetail}.tsx as in invoice_list.test.tsx and
//   invoice_detail.test.tsx. Every invoice-row and revision-block element sets inline style
//   minWidth 0 and overflowWrap "anywhere" (or "break-word") so long values wrap.
//   src/app/layout.tsx wraps its children in console-kit ThemeScope (light and dark).
// jsdom has no layout engine, so the 320 px check is static: no width, min-width or
// max-width over 320 px in the source (outside lib/) or in the rendered inline styles.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { type ThemeName, ThemeScope } from "@kyrbeis/console-kit";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { InvoiceList } from "../src/components/InvoiceList.js";
import { caRoutes, clientOver, DOC, entry, FY, indexRoutes, L } from "./helpers.js";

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

function expectNoWideInlineWidths(container: HTMLElement) {
  for (const el of container.querySelectorAll<HTMLElement>("[style]")) {
    expect(oversizedWidths(el.getAttribute("style") ?? ""), el.outerHTML).toEqual([]);
  }
}

function expectWrapping(rows: HTMLElement[]) {
  expect(rows.length).toBeGreaterThan(0);
  for (const row of rows) {
    if (row.classList.contains("kk-wrap")) continue;
    expect(parseFloat(row.style.minWidth)).toBe(0);
    expect(["anywhere", "break-word"]).toContain(row.style.overflowWrap);
  }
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
    expect(readFileSync(join(SRC, "app", "layout.tsx"), "utf8")).toContain("ThemeScope");
  });

  for (const theme of ["light", "dark"] as ThemeName[]) {
    it(`renders the business view in the ${theme} theme with wrapping rows`, async () => {
      const long = "Very Long Buyer Name ".repeat(12).trim();
      const entries = [{ ...entry("INV-1", "2025-05-01", "100"), buyer: long }];
      const { client } = clientOver(await indexRoutes(entries));
      const { container } = render(
        <ThemeScope theme={theme}>{await InvoiceList({ client, ledgerId: L, fy: FY })}</ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(screen.getAllByTestId("invoice-row")[0]?.textContent).toContain(long);
      expectWrapping(screen.getAllByTestId("invoice-row"));
      expectNoWideInlineWidths(container);
    });

    it(`renders the CA view in the ${theme} theme with wrapping blocks`, async () => {
      const { client } = clientOver(caRoutes(3));
      const { container } = render(
        <ThemeScope theme={theme}>
          {await InvoiceDetail({ client, ledgerId: L, id: DOC })}
        </ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expectWrapping(screen.getAllByTestId("revision-block"));
      expectNoWideInlineWidths(container);
    });
  }
});
