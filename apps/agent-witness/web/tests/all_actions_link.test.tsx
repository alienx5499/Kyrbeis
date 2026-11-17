// @vitest-environment jsdom
// proves D8.6
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { HomeView } from "../src/components/home/HomeView.js";
import type { HomeData } from "../src/lib/home.js";
import { detailWith } from "./support/fixtures.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const row = (id: string) => ({
  id,
  tool: "write",
  path: "src/a.rs",
  pathKind: "path" as const,
  at: "2026-01-01T10:00:00Z",
  status: "ok",
});
const data = (): HomeData => ({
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
  selected: { sessionId: "s1", actions: [row("a1")], nextOffset: 50 },
  detail: detailWith(),
});

describe("all_actions_link_stays_on_page", () => {
  it("points at the in-page record, not at raw JSON", () => {
    render(<HomeView data={data()} />);
    const link = screen.getByRole("link", { name: /all of this session/i });
    expect(link.getAttribute("href")).toBe("#record");
    expect(document.getElementById("record")).not.toBeNull();
  });

  it("keeps the session chip selected and show more available after a click", () => {
    const fetchSpy = vi.fn();
    vi.stubGlobal("fetch", fetchSpy);
    render(<HomeView data={data()} />);
    fireEvent.click(screen.getByRole("link", { name: /all of this session/i }));
    expect(fetchSpy).not.toHaveBeenCalled();
    expect(document.querySelector(".kk-chip")?.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole("button", { name: "show more" })).toBeTruthy();
  });
});
