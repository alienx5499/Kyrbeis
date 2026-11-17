// @vitest-environment jsdom
// proves D8.6
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ActionList } from "../src/components/home/ActionList.js";
import { HomeView } from "../src/components/home/HomeView.js";
import type { HomeData } from "../src/lib/home.js";
import { detailWith } from "./support/fixtures.js";

afterEach(cleanup);

const LABEL = "Download this action's proof (JSON)";
const row = (id: string) => ({
  id,
  tool: "write",
  path: "src/a.rs",
  pathKind: "path" as const,
  at: "2026-01-01T10:00:00Z",
  status: "ok",
});
const list = (selectedActionId: string | null) => (
  <ActionList
    sessionId="s1"
    actions={[row("a1"), row("a 2")]}
    selectedActionId={selectedActionId}
    hasMore={false}
    onSelect={() => {}}
    onMore={() => {}}
  />
);

describe("download_hidden_without_selection", () => {
  it("renders no download control when no action is selected", () => {
    render(list(null));
    expect(screen.queryByText(LABEL)).toBeNull();
    expect(screen.queryByText(/proof bundle/i)).toBeNull();
  });
});

describe("download_points_to_selected_action", () => {
  it("links to the selected action's JSON", () => {
    render(list("a 2"));
    const link = screen.getByRole("link", { name: LABEL });
    expect(link.getAttribute("href")).toBe("/witness/api/action?id=a%202");
  });

  it("in the home view follows the first action", () => {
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
      selected: { sessionId: "s1", actions: [row("a1")], nextOffset: null },
      detail: detailWith(),
    };
    render(<HomeView data={data} />);
    expect(screen.getByRole("link", { name: LABEL }).getAttribute("href")).toBe(
      "/witness/api/action?id=a1",
    );
  });
});
