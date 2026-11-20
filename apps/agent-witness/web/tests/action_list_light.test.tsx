// @vitest-environment jsdom
// proves N6.1, N6.2, N6.3
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ActionList } from "../src/components/home/ActionList.js";
import type { ActionRow } from "../src/lib/actions.js";
import { ACTION_PAGE_SIZE } from "../src/lib/limit.js";

afterEach(cleanup);

const rows = (n: number): ActionRow[] =>
  Array.from({ length: n }, (_, i) => ({
    id: `a${i}`,
    tool: `tool-${i}`,
    path: `src/f${i}.ts`,
    pathKind: "path" as const,
    at: "2026-11-15T13:09:00Z",
    status: "ok",
  }));

/** Row CSS lives in Kit `css/record.ts` or a new `actionRows.css.ts`; jsdom has no layout, so the rules are read as text. */
function rowCss(): string {
  const files = [
    "../../../../skeleton/packages/console-kit/src/css/record.ts",
    "../src/components/home/actionRows.css.ts",
  ];
  return files
    .map((f) => fileURLToPath(new URL(f, import.meta.url)))
    .filter((p) => existsSync(p))
    .map((p) => readFileSync(p, "utf8"))
    .join("\n");
}

const renderList = (n: number) =>
  render(
    <ActionList
      sessionId="s1"
      actions={rows(n)}
      selectedActionId={null}
      hasMore={false}
      onSelect={() => undefined}
      onMore={() => undefined}
    />,
  );

describe("action_rows_are_light", () => {
  it("draws flat rows with a dashed hairline and no per-row card", () => {
    const { container } = renderList(3);
    const items = Array.from(container.querySelectorAll("ol > li"));
    expect(items).toHaveLength(3);
    for (const li of items) {
      expect(li.className).not.toMatch(/card/);
      expect(li.querySelector("[class*='card']")).toBeNull();
      expect(li.className).toContain("kk-action-row");
    }
    expect(rowCss()).toMatch(/\.kk-action-row\s*\{[^}]*1px dashed/);
    // the row button must beat the generic `.kk-root button` box (border and surface)
    expect(rowCss()).toMatch(/\.kk-root \.kk-action-btn\{[^}]*border:0[^}]*background:transparent/);
  });
});

describe("twenty_per_page_then_show_more", () => {
  const list = (n: number, hasMore: boolean, onMore: () => void) => (
    <ActionList
      sessionId="s1"
      actions={rows(n)}
      selectedActionId={null}
      hasMore={hasMore}
      onSelect={() => undefined}
      onMore={onMore}
    />
  );

  it("shows every loaded row, and one click asks for exactly one more page", () => {
    let asked = 0;
    const onMore = () => {
      asked += 1;
    };
    const { container, rerender } = render(list(ACTION_PAGE_SIZE, true, onMore));
    const count = () => container.querySelectorAll("ol > li").length;
    const more = () => screen.queryByRole("button", { name: /show more/i });
    expect(count()).toBe(20);
    fireEvent.click(more() as HTMLElement);
    expect(asked).toBe(1);
    rerender(list(40, true, onMore));
    expect(count()).toBe(40);
    fireEvent.click(more() as HTMLElement);
    expect(asked).toBe(2);
    rerender(list(45, false, onMore));
    expect(count()).toBe(45);
    expect(more()).toBeNull();
  });
});

describe("narrow_row_stacks_time", () => {
  it("stacks the time under the tool name at 390 px and wraps at word boundaries", () => {
    const css = rowCss().replace(/\s+/g, " ");
    const narrow = css.match(/@media\s*\(max-width:\s*(\d+)px\)\s*\{(.*?\}\s*)\}/);
    expect(narrow, "a narrow @media rule for action rows").not.toBeNull();
    expect(Number(narrow?.[1])).toBeGreaterThanOrEqual(390);
    expect(narrow?.[2]).toContain(".kk-action-btn");
    expect(css).toMatch(/\.kk-action-btn\s*\{[^}]*overflow-wrap:\s*break-word/);
    expect(css).toMatch(/\.kk-action-btn\s*\{[^}]*word-break:\s*normal/);
    expect(css).not.toContain("overflow-wrap:anywhere");
  });
});
