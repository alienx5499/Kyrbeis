// @vitest-environment jsdom
// Tests for the Timeline page body (task 13.1; proves W9.3, W9.5, W9.6, W9.7, W9.8).
// No network: data comes from loadTimeline over a fake fetch (tests/support/fixtures.ts).
//
// Component interfaces these tests define (13.2 must implement them):
//   src/components/Timeline.tsx
//     export type TimelineResult =
//       | { kind: "loading" }
//       | { kind: "empty" }
//       | { kind: "error"; error: ApiError }
//       | { kind: "filled"; timeline: Timeline };   // Timeline from src/lib/timeline.ts
//     export function Timeline({ result }: { result: TimelineResult }): JSX.Element
//   loading -> console-kit LoadingView, empty -> EmptyView, error -> ONLY ErrorView
//   (no session or action data in the DOM), filled -> one element per session
//   (data-testid="session-row") holding its actions in order (data-testid="action-row"),
//   each action showing tool, path or the text "redacted", time and status.
//   src/components/SessionRow.tsx / ActionRow.tsx are used by Timeline.
// The console-kit views render role="status" (loading, empty) and role="alert" (error);
// LoadingView holds a .spinner element, EmptyView does not.
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ApiError } from "@kyrbeis/console-kit";
import { Timeline } from "../src/components/Timeline.js";
import { loadTimeline } from "../src/lib/timeline.js";
import { clientFor, filledRoutes, filledTimeline, INDEX, docUrl, L } from "./support/fixtures.js";

afterEach(cleanup);

describe("timeline_loading_state", () => {
  it("shows the console-kit loading view and no rows", () => {
    const { container } = render(<Timeline result={{ kind: "loading" }} />);
    expect(screen.getByRole("status")).toBeTruthy();
    expect(container.querySelector(".spinner")).not.toBeNull();
    expect(screen.queryAllByTestId("session-row")).toHaveLength(0);
  });
});

describe("timeline_empty_state", () => {
  it("shows the empty view when the index document does not exist", async () => {
    const timeline = await loadTimeline(clientFor({}), L);
    expect(timeline.sessions).toHaveLength(0);
    const { container } = render(<Timeline result={{ kind: "empty" }} />);
    expect(screen.getByRole("status")).toBeTruthy();
    expect(container.querySelector(".spinner")).toBeNull();
    expect(screen.queryAllByTestId("session-row")).toHaveLength(0);
  });
});

describe("timeline_error_state", () => {
  it("shows only the error view, with no session or action data", async () => {
    // The index lists a session and one action loads, then another request fails.
    const routes = { ...filledRoutes, [docUrl("actions", "a2")]: { status: 500, body: { error: "internal", message: "Something went wrong." } } };
    let error: ApiError | undefined;
    try {
      await loadTimeline(clientFor(routes), L);
    } catch (e) {
      error = e as ApiError;
    }
    expect(error).toBeInstanceOf(ApiError);
    const { container } = render(<Timeline result={{ kind: "error", error: error as ApiError }} />);
    expect(screen.getByRole("alert").textContent).toContain((error as ApiError).code);
    expect(screen.queryAllByTestId("session-row")).toHaveLength(0);
    expect(screen.queryAllByTestId("action-row")).toHaveLength(0);
    const text = container.textContent ?? "";
    for (const leaked of ["fsWrite", "readFile", "src/main.rs", "docs/notes.md", "redacted", "recorded", INDEX]) {
      expect(text).not.toContain(leaked);
    }
  });
});

describe("timeline_filled_state", () => {
  it("shows sessions with their actions in order, tool, path, time and status", async () => {
    const timeline = await filledTimeline();
    render(<Timeline result={{ kind: "filled", timeline }} />);
    const sessions = screen.getAllByTestId("session-row");
    expect(sessions).toHaveLength(2);

    const first = within(sessions[0] as HTMLElement).getAllByTestId("action-row");
    expect(first).toHaveLength(2);
    expect(first[0]?.textContent).toContain("fsWrite");
    expect(first[0]?.textContent).toContain("src/main.rs");
    expect(first[0]?.textContent).toContain("2026-01-01T10:01:00Z");
    expect(first[0]?.textContent).toContain("recorded");

    // A stored null path shows the text "redacted" and no path.
    expect(first[1]?.textContent).toContain("readFile");
    expect(first[1]?.textContent).toContain("redacted");

    const second = within(sessions[1] as HTMLElement).getAllByTestId("action-row");
    expect(second).toHaveLength(1);
    expect(second[0]?.textContent).toContain("docs/notes.md");

    const all = screen.getAllByTestId("action-row").map((r) => r.textContent ?? "");
    expect(all[0]).toContain("fsWrite");
    expect(all[1]).toContain("readFile");
    expect(all[2]).toContain("shell");
  });
});
