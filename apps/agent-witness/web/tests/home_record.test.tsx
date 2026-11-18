// @vitest-environment jsdom
// proves D8.4, D8.5, D8.6, D9.2, D9.3, D10.2, D3.6
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ActionList } from "../src/components/home/ActionList.js";
import { SessionChips } from "../src/components/home/SessionChips.js";
import { type HomeFetchers, useHome } from "../src/components/home/useHome.js";
import type { ActionPage } from "../src/lib/actions.js";
import type { HomeData } from "../src/lib/home.js";
import type { SessionChip } from "../src/lib/sessions.js";
import { detailWith } from "./support/fixtures.js";

afterEach(cleanup);

const chip = (n: number, mark: SessionChip["mark"] = "sealed"): SessionChip => ({
  id: `s${n}`,
  startedAt: `2026-01-${String(n).padStart(2, "0")}T10:00:00Z`,
  stoppedAt: null,
  mark,
  actionIds: [`a${n}`],
});
const chips = (n: number): SessionChip[] =>
  Array.from({ length: n }, (_, i) => chip(n - i, i === 1 ? "waiting" : "sealed"));
const action = (id: string, path: string | null = "src/a.rs") => ({
  id,
  tool: "write",
  path: path ?? "redacted",
  pathKind: path === null ? ("redacted" as const) : ("path" as const),
  at: "2026-01-01T10:00:00Z",
  status: "ok",
});
const page = (ids: string[], nextOffset: number | null): ActionPage => ({
  actions: ids.map((id) => action(id)),
  nextOffset,
});

describe("session chips", () => {
  const html = (list = chips(10), selected = "s10", hasOlder = true) =>
    renderToStaticMarkup(
      <SessionChips
        chips={list}
        selectedId={selected}
        hasOlder={hasOlder}
        onSelect={() => {}}
        onOlder={() => {}}
      />,
    );

  it("shows one chip per session with a mark word and only the newest pressed", () => {
    const out = html();
    expect(out.match(/class="kk-chip"/g)).toHaveLength(10);
    expect(out.match(/aria-pressed="true"/g)).toHaveLength(1);
    expect(out).toContain("sealed to Bitcoin");
    expect(out).toContain("waiting for a seal");
    expect(out).toContain("10 Jan 10:00 \u00b7 1 action");
  });

  it("shows the Legend once and a show older button only when older sessions exist", () => {
    expect(html().match(/aria-label="Legend"/g)).toHaveLength(1);
    expect(html()).toContain("show older");
    expect(html(chips(3), "s3", false)).not.toContain("show older");
  });

  it("uses no inline style and no em dash", () => {
    const out = html();
    expect(out).not.toContain("style=");
    expect(out).not.toContain("\u2014");
  });
});

describe("action list", () => {
  const list = (props: Partial<React.ComponentProps<typeof ActionList>> = {}) =>
    renderToStaticMarkup(
      <ActionList
        sessionId="s1"
        actions={[action("a1"), action("a2", null)]}
        selectedActionId="a1"
        hasMore={false}
        onSelect={() => {}}
        onMore={() => {}}
        {...props}
      />,
    );

  it("shows seq number, bold tool, mono time and the path label on its own line", () => {
    const out = list();
    expect(out).toContain('<span class="kk-seq">1</span>');
    expect(out).toContain('<span class="kk-seq">2</span>');
    expect(out).toContain("<strong>write</strong>");
    expect(out).toMatch(/<time class="mono"[^>]*>1 Jan 2026, 10:00 UTC<\/time>/);
    expect(out).toMatch(/<span class="mono kk-action-path[^"]*">src\/a\.rs<\/span>/);
    expect(out).toMatch(/kk-action-path[^>]*>redacted</);
  });

  it("marks only the selected row", () => {
    const out = list();
    expect(out.match(/kk-action-selected/g)).toHaveLength(1);
    expect(out).toMatch(/kk-action-selected[^>]*>[\s\S]*?a\.rs/);
  });

  it("offers show more only with a next page", () => {
    expect(list()).not.toContain("show more");
    expect(list({ hasMore: true })).toContain("show more");
  });

  it("offers the download link and a quiet link to all actions", () => {
    const out = list();
    expect(out).toContain("Download this action&#x27;s proof (JSON)");
    expect(out).toMatch(/<a [^>]*class="kk-btn kk-btn-quiet"/);
    expect(out).not.toContain("style=");
    expect(out).not.toContain("\u2014");
  });
});

function Harness({ initial, fetchers }: { initial: HomeData; fetchers: HomeFetchers }) {
  const h = useHome(initial, fetchers);
  return (
    <div>
      <SessionChips
        chips={h.chips}
        selectedId={h.selectedId}
        hasOlder={h.olderIds.length > 0}
        onSelect={h.selectSession}
        onOlder={h.showOlder}
      />
      <ActionList
        sessionId={h.selectedId}
        actions={h.actions}
        selectedActionId={h.selectedActionId}
        hasMore={h.nextOffset !== null}
        onSelect={h.selectAction}
        onMore={h.showMore}
      />
      <p data-testid="detail">{h.detail === null ? "none" : "detail"}</p>
    </div>
  );
}

function initial(): HomeData {
  return {
    stats: { sessions: 12, actions: 10, capped: true, lastBlock: null },
    chips: chips(10),
    olderIds: ["o1", "o2"],
    selected: { sessionId: "s10", ...page(["a10"], 50) },
    detail: detailWith(),
  };
}

function fetchers(over: Partial<HomeFetchers> = {}): HomeFetchers {
  return {
    fetchActions: vi.fn(async () => page(["x1", "x2"], null)),
    fetchSessions: vi.fn(async () => ({
      chips: [chip(20), chip(19)],
      lastBlock: null,
      olderIds: [],
    })),
    fetchAction: vi.fn(async () => detailWith()),
    ...over,
  };
}

describe("useHome behaviour", () => {
  it("choosing a chip loads its actions and selects it", async () => {
    const f = fetchers();
    render(<Harness initial={initial()} fetchers={f} />);
    fireEvent.click(screen.getByRole("button", { name: /7 Jan 10:00/ }));
    await waitFor(() => expect(f.fetchActions).toHaveBeenCalledWith("s7", 0));
    await waitFor(() => expect(screen.getAllByText("write").length).toBe(2));
    expect(screen.getByRole("button", { name: /7 Jan 10:00/ }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    expect(screen.getByRole("button", { name: /10 Jan 10:00/ }).getAttribute("aria-pressed")).toBe(
      "false",
    );
  });

  it("show older calls fetchSessions with the index position and appends chips", async () => {
    const f = fetchers();
    render(<Harness initial={initial()} fetchers={f} />);
    fireEvent.click(screen.getByRole("button", { name: "show older" }));
    await waitFor(() => expect(f.fetchSessions).toHaveBeenCalledWith(2));
    await waitFor(() => expect(document.querySelectorAll(".kk-chip").length).toBe(12));
    expect(screen.queryByRole("button", { name: "show older" })).toBeNull();
  });

  it("show more appends the next page at its offset", async () => {
    const f = fetchers();
    render(<Harness initial={initial()} fetchers={f} />);
    fireEvent.click(screen.getByRole("button", { name: "show more" }));
    await waitFor(() => expect(f.fetchActions).toHaveBeenCalledWith("s10", 50));
    await waitFor(() => expect(screen.getAllByText("write").length).toBe(3));
    expect(screen.queryByRole("button", { name: "show more" })).toBeNull();
  });

  it("choosing an action loads its detail", async () => {
    const f = fetchers();
    render(<Harness initial={initial()} fetchers={f} />);
    fireEvent.click(screen.getByRole("button", { name: /write/ }));
    await waitFor(() => expect(f.fetchAction).toHaveBeenCalledWith("a10"));
  });

  it("a failed fetch leaves the list as it was", async () => {
    const f = fetchers({ fetchActions: vi.fn(async () => Promise.reject(new Error("x"))) });
    render(<Harness initial={initial()} fetchers={f} />);
    fireEvent.click(screen.getByRole("button", { name: "show more" }));
    await waitFor(() => expect(f.fetchActions).toHaveBeenCalled());
    expect(screen.getAllByText("write").length).toBe(1);
  });
});
