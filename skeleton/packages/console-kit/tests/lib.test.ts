// @vitest-environment jsdom

import { act, cleanup, render } from "@testing-library/react";
import { createElement, type ReactNode } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { ApiError, FIXED_ERROR } from "../src/api.js";
import { isHex64, safeFromHex } from "../src/lib/hex.js";
import { blockUrl } from "../src/lib/links.js";
import { type ResourceState, useResource } from "../src/lib/useResource.js";

afterEach(cleanup);

const H64 = "ab".repeat(32);

describe("hex helpers", () => {
  it("isHex64 accepts exactly 64 hex characters, either case", () => {
    expect(isHex64(H64)).toBe(true);
    expect(isHex64(H64.toUpperCase())).toBe(true);
  });

  it.each([
    ["short", H64.slice(1)],
    ["long", `${H64}a`],
    ["non-hex", `zz${H64.slice(2)}`],
    ["empty", ""],
    ["padded", ` ${H64}`],
    ["0x prefix", `0x${H64.slice(2)}`],
  ])("isHex64 rejects %s", (_n, v) => {
    expect(isHex64(v)).toBe(false);
  });

  it("safeFromHex decodes valid hex and returns null otherwise", () => {
    expect(safeFromHex("00ff10")).toEqual(new Uint8Array([0, 255, 16]));
    expect(safeFromHex("abc")).toBeNull();
    expect(safeFromHex("zz")).toBeNull();
  });
});

describe("blockUrl", () => {
  it("links a 64-hex hash to mempool.space", () => {
    expect(blockUrl(H64)).toBe(`https://mempool.space/block/${H64}`);
  });

  it.each([
    ["short", "abcd"],
    ["non-hex", "g".repeat(64)],
    ["path injection", `../${H64.slice(3)}`],
    ["scheme", "javascript:alert(1)"],
    ["empty", ""],
  ])("returns null for %s", (_n, v) => {
    expect(blockUrl(v)).toBeNull();
  });
});

type Deferred<T> = { promise: Promise<T>; resolve: (v: T) => void; reject: (e: unknown) => void };
function deferred<T>(): Deferred<T> {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

interface ProbeProps {
  load: () => Promise<string>;
  deps: readonly unknown[];
  seen: { current: ResourceState<string> | null };
  onRender?: () => void;
}
function Probe({ load, deps, seen, onRender }: ProbeProps): ReactNode {
  onRender?.();
  seen.current = useResource(load, deps);
  return null;
}
function harness(load: () => Promise<string>, deps: readonly unknown[]) {
  const seen: { current: ResourceState<string> | null } = { current: null };
  render(createElement(Probe, { load, deps, seen }));
  return { seen };
}

describe("useResource", () => {
  it("is loading, then ready with the data", async () => {
    const d = deferred<string>();
    const { seen } = harness(() => d.promise, []);
    expect(seen.current?.status).toBe("loading");
    await act(async () => d.resolve("hello"));
    expect(seen.current).toEqual({ status: "ready", data: "hello" });
  });

  it("keeps an ApiError as is", async () => {
    const err = new ApiError("not_found", "No such document.");
    const { seen } = harness(() => Promise.reject(err), []);
    await act(async () => {});
    expect(seen.current).toEqual({ status: "error", error: err });
  });

  it("maps a non-ApiError to FIXED_ERROR", async () => {
    const { seen } = harness(() => Promise.reject(new TypeError("secret detail")), []);
    await act(async () => {});
    expect(seen.current).toEqual({ status: "error", error: FIXED_ERROR });
  });

  it("maps a synchronous throw to FIXED_ERROR", async () => {
    const { seen } = harness(() => {
      throw new Error("boom");
    }, []);
    await act(async () => {});
    expect(seen.current).toEqual({ status: "error", error: FIXED_ERROR });
  });

  it("ignores a stale result after deps change", async () => {
    const first = deferred<string>();
    const second = deferred<string>();
    const seen: { current: ResourceState<string> | null } = { current: null };
    const view = render(createElement(Probe, { load: () => first.promise, deps: [0], seen }));
    view.rerender(createElement(Probe, { load: () => second.promise, deps: [1], seen }));
    await act(async () => second.resolve("new"));
    await act(async () => first.resolve("old"));
    expect(seen.current).toEqual({ status: "ready", data: "new" });
  });

  it("does not run its result handling after unmount", async () => {
    const d = deferred<string>();
    let renders = 0;
    const seen: { current: ResourceState<string> | null } = { current: null };
    const view = render(
      createElement(Probe, {
        load: () => d.promise,
        deps: [],
        seen,
        onRender: () => {
          renders += 1;
        },
      }),
    );
    const before = renders;
    view.unmount();
    await act(async () => d.resolve("late"));
    expect(renders).toBe(before);
  });
});
