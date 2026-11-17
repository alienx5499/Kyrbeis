// @vitest-environment jsdom
// proves D7.4, D8.7
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AppHeader } from "../src/components/AppHeader.js";
import { HomeView } from "../src/components/home/HomeView.js";
import type { HomeData } from "../src/lib/home.js";
import { detailWith } from "./support/fixtures.js";

vi.mock("next/navigation", () => ({ usePathname: () => "/" }));
afterEach(cleanup);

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
  selected: {
    sessionId: "s1",
    actions: [
      {
        id: "a1",
        tool: "write",
        path: "src/a.rs",
        pathKind: "path",
        at: "2026-01-01T10:00:00Z",
        status: "ok",
      },
    ],
    nextOffset: null,
  },
  detail: detailWith(),
});

describe("verify_link_has_target", () => {
  it("the Verify nav hash matches an element id on the home page", () => {
    render(
      <>
        <AppHeader />
        <HomeView data={data()} />
      </>,
    );
    const main = within(screen.getByRole("navigation", { name: "Main" }));
    const href = main.getByRole("link", { name: "Verify" }).getAttribute("href") ?? "";
    const hash = href.split("#")[1] ?? "";
    expect(hash).not.toBe("");
    expect(document.getElementById(hash)).not.toBeNull();
  });
});
