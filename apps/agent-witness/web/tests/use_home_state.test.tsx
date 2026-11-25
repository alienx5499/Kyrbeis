// @vitest-environment jsdom
// Pins every value the record section's state hook returns across loads, pages and failures.
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { type HomeFetchers, useHome } from "../src/components/home/useHome.js";
import type { ActionPage } from "../src/lib/actions.js";
import type { HomeData } from "../src/lib/home.js";
import type { SessionChip } from "../src/lib/sessions.js";
import { detailWith } from "./support/fixtures.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const chip = (n: number): SessionChip => ({
  id: `s${n}`,
  startedAt: "2026-01-01T10:00:00Z",
  stoppedAt: null,
  mark: "sealed",
  actionCount: 1,
});
const action = (id: string) => ({
  id,
  tool: "write",
  path: "a.rs",
  pathKind: "path" as const,
  at: "2026-01-01T10:00:00Z",
  status: "ok",
});
const page = (ids: string[], nextOffset: number | null): ActionPage => ({
  actions: ids.map(action),
  nextOffset,
});
const FIRST = detailWith();
const OTHER = detailWith({ history: [] });

function initial(chipCount = 6): HomeData {
  return {
    stats: { sessions: 12, actions: 10, capped: true, lastBlock: null },
    chips: Array.from({ length: chipCount }, (_, i) => chip(chipCount - i)),
    olderIds: ["o1", "o2"],
    selected: { sessionId: `s${chipCount}`, ...page(["a1"], 50) },
    detail: FIRST,
  };
}

function fetchers(over: Partial<HomeFetchers> = {}): HomeFetchers {
  return {
    fetchActions: vi.fn(async () => page(["x1", "x2"], null)),
    fetchSessions: vi.fn(async () => ({ chips: [chip(20)], lastBlock: null, olderIds: ["o9"] })),
    fetchAction: vi.fn(async () => OTHER),
    ...over,
  };
}

const view = (h: ReturnType<typeof useHome>) => ({
  chips: h.chips.map((c) => c.id),
  olderIds: h.olderIds,
  selectedId: h.selectedId,
  actions: h.actions.map((a) => a.id),
  nextOffset: h.nextOffset,
  selectedActionId: h.selectedActionId,
  detail: h.detail,
  error: h.error,
  busy: h.busy,
});
const START = {
  chips: ["s6", "s5", "s4", "s3", "s2", "s1"],
  olderIds: ["o1", "o2"],
  selectedId: "s6",
  actions: ["a1"],
  nextOffset: 50,
  selectedActionId: "a1",
  detail: FIRST,
  error: false,
  busy: false,
};

function phone(matches: boolean) {
  vi.stubGlobal(
    "matchMedia",
    vi.fn(() => ({ matches, addEventListener: () => {}, removeEventListener: () => {} })),
  );
}

describe("useHome state", () => {
  it("starts from the server data", () => {
    const { result } = renderHook(() => useHome(initial(), fetchers()));
    expect(view(result.current)).toEqual(START);
  });

  it("starts empty when no session is selected", () => {
    const data = { ...initial(0), selected: null, detail: null };
    const { result } = renderHook(() => useHome(data, fetchers()));
    expect(view(result.current)).toMatchObject({
      chips: [],
      selectedId: "",
      actions: [],
      nextOffset: null,
      selectedActionId: null,
      detail: null,
    });
  });

  it("show more appends the next page of the selected session", async () => {
    const f = fetchers();
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.showMore());
    expect(f.fetchActions).toHaveBeenCalledWith("s6", 50);
    expect(view(result.current)).toEqual({
      ...START,
      actions: ["a1", "x1", "x2"],
      nextOffset: null,
    });
  });

  it("show more does nothing without a next page", async () => {
    const f = fetchers();
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.showMore());
    await act(() => result.current.showMore());
    expect(f.fetchActions).toHaveBeenCalledTimes(1);
  });

  it("show older appends the older sessions", async () => {
    const f = fetchers();
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.showOlder());
    expect(f.fetchSessions).toHaveBeenCalledWith(2);
    expect(view(result.current)).toEqual({
      ...START,
      chips: [...START.chips, "s20"],
      olderIds: ["o9"],
    });
  });

  it("on a phone shows four chips and expands before fetching older sessions", async () => {
    phone(true);
    const f = fetchers();
    const { result } = renderHook(() => useHome(initial(), f));
    expect(view(result.current)).toMatchObject({
      chips: ["s6", "s5", "s4", "s3"],
      olderIds: ["s2", "s1", "o1", "o2"],
    });
    await act(() => result.current.showOlder());
    expect(f.fetchSessions).not.toHaveBeenCalled();
    expect(view(result.current)).toEqual(START);
  });

  it("choosing a session loads its first page and the first action's detail", async () => {
    const f = fetchers();
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.selectSession("s3"));
    expect(f.fetchActions).toHaveBeenCalledWith("s3", 0);
    expect(f.fetchAction).toHaveBeenCalledWith("x1");
    expect(view(result.current)).toEqual({
      ...START,
      selectedId: "s3",
      actions: ["x1", "x2"],
      nextOffset: null,
      selectedActionId: "x1",
      detail: OTHER,
    });
  });

  it("choosing an empty session clears the action and detail without a detail fetch", async () => {
    const f = fetchers({ fetchActions: vi.fn(async () => page([], null)) });
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.selectSession("s2"));
    expect(f.fetchAction).not.toHaveBeenCalled();
    expect(view(result.current)).toMatchObject({
      selectedId: "s2",
      actions: [],
      selectedActionId: null,
      detail: null,
    });
  });

  it("choosing an action loads its detail and keeps the page", async () => {
    const f = fetchers();
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.selectAction("a1"));
    expect(f.fetchAction).toHaveBeenCalledWith("a1");
    expect(view(result.current)).toEqual({ ...START, detail: OTHER });
  });

  it("a failure sets error, keeps every value, and the next success clears it", async () => {
    const f = fetchers({
      fetchActions: vi.fn(async () => page(["x1"], null)),
      fetchAction: vi
        .fn<HomeFetchers["fetchAction"]>()
        .mockRejectedValueOnce(new Error("x"))
        .mockResolvedValue(OTHER),
    });
    const { result } = renderHook(() => useHome(initial(), f));
    await act(() => result.current.selectSession("s3"));
    expect(view(result.current)).toEqual({ ...START, error: true });
    await act(() => result.current.selectAction("a1"));
    expect(view(result.current)).toEqual({ ...START, detail: OTHER });
  });

  it("is busy while a call is pending and not after", async () => {
    let done: (d: typeof OTHER) => void = () => {};
    const f = fetchers({ fetchAction: vi.fn(() => new Promise<typeof OTHER>((r) => (done = r))) });
    const { result } = renderHook(() => useHome(initial(), f));
    let pending: Promise<void> = Promise.resolve();
    act(() => {
      pending = result.current.selectAction("a1") as unknown as Promise<void>;
    });
    expect(result.current.busy).toBe(true);
    expect(result.current.error).toBe(false);
    await act(async () => {
      done(OTHER);
      await pending;
    });
    expect(view(result.current)).toEqual({ ...START, detail: OTHER });
  });
});
