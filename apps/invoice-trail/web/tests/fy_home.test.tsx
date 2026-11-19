// @vitest-environment jsdom
// T5 of trust-fixes: the home page opens on the newest financial year that has invoices.
// proves T5.1, T5.2, T5.3, T5.4
// No network: data comes from the fake fetch in tests/helpers.ts. Today is fixed to May 2026,
// so the current financial year is 2026 and the five-year window is 2026 down to 2022.
import { cleanup, render, screen } from "@testing-library/react";
import { cloneElement, createElement, Fragment, isValidElement, type ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Page from "../src/app/page.js";
import { indexId } from "../src/lib/index-id.js";
import { BASE, docUrl, entry, fakeFetch, indexDoc, L, type Route } from "./helpers.js";

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date("2026-05-10T10:00:00Z"));
  vi.stubEnv("KYRBEIS_API_URL", BASE);
  vi.stubEnv("INVOICE_TRAIL_LEDGER_ID", L);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

/** Awaits async server components so jsdom can render the whole page tree. */
async function resolve(node: ReactNode): Promise<ReactNode> {
  if (Array.isArray(node)) return Promise.all(node.map(resolve));
  if (!isValidElement(node)) return node;
  const el = node as React.ReactElement<{ children?: ReactNode }>;
  if (typeof el.type === "function") {
    const out = await (el.type as (p: unknown) => ReactNode | Promise<ReactNode>)(el.props);
    return resolve(out);
  }
  if (el.props.children === undefined) return el;
  return cloneElement(el, undefined, await resolve(el.props.children));
}

async function home(
  years: number[],
  search: Record<string, string> = {},
  total: (y: number) => string = () => "100",
) {
  const routes: Record<string, Route> = {};
  for (const y of years) {
    routes[docUrl("index", await indexId(y))] = {
      body: indexDoc([entry(`INV-${y}`, `${y}-06-01`, total(y))]),
    };
  }
  const fake = fakeFetch(routes);
  vi.stubGlobal("fetch", fake.fetchImpl);
  const tree = await resolve(
    createElement(Fragment, null, await Page({ searchParams: Promise.resolve(search) })),
  );
  render(tree);
  return fake.calls;
}

const switcherYears = () =>
  screen
    .getAllByRole("link")
    .map((a) => /\?fy=(\d{4})$/.exec(a.getAttribute("href") ?? "")?.[1])
    .filter((y): y is string => y !== undefined);

describe("home_defaults_to_newest_fy_with_invoices", () => {
  it("opens on 2025 when only 2025 and 2023 have invoices and today is in 2026", async () => {
    await home([2025, 2023]);
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Invoices, FY 2025");
    expect(screen.getByText("INV-2025")).toBeTruthy();
    expect(screen.queryByText("INV-2023")).toBeNull();
  });

  it("opens on the current year when no year has invoices", async () => {
    await home([]);
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Invoices, FY 2026");
  });

  it("an explicit ?fy= wins, even outside the window", async () => {
    await home([2025, 2018], { fy: "2018" });
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Invoices, FY 2018");
  });

  it("probes five years and reuses the probe for the list", async () => {
    const calls = await home([2025]);
    expect(calls).toHaveLength(5);
    expect(calls.every((c) => c.method === "GET")).toBe(true);
  });

  it("one more request only for an explicit year outside the window", async () => {
    const calls = await home([2025, 2018], { fy: "2018" });
    expect(calls).toHaveLength(6);
  });
});

describe("home_survives_malformed_index", () => {
  it("a malformed total shows the kit error view for that year, never a crash", async () => {
    await home([2025, 2023], {}, (y) => (y === 2025 ? "abc" : "100"));
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Invoices, FY 2025");
    expect(screen.getByRole("alert").textContent).toContain("malformed");
    expect(screen.queryByText("INV-2025")).toBeNull();
    expect(switcherYears()).toEqual(["2025", "2023"]);
  });

  it("the other years still open normally", async () => {
    await home([2025, 2023], { fy: "2023" }, (y) => (y === 2025 ? "abc" : "100"));
    expect(screen.getByText("INV-2023")).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("an unreachable ledger shows the error view, not a crash", async () => {
    vi.stubGlobal("fetch", (async () => {
      throw new Error("down");
    }) as typeof fetch);
    const tree = await resolve(
      createElement(Fragment, null, await Page({ searchParams: Promise.resolve({}) })),
    );
    render(tree);
    expect(screen.getByRole("alert").textContent).toContain("network");
  });
});

describe("fy_switcher_lists_years_with_invoices", () => {
  it("has one link per year with invoices, newest first, and none for empty years", async () => {
    await home([2023, 2025, 2022]);
    expect(switcherYears()).toEqual(["2025", "2023", "2022"]);
  });

  it("marks only the shown year with aria-current", async () => {
    await home([2025, 2023], { fy: "2023" });
    const current = screen
      .getAllByRole("link")
      .filter((a) => a.getAttribute("aria-current") === "page");
    expect(current).toHaveLength(1);
    expect(current[0]?.getAttribute("href")).toMatch(/\?fy=2023$/);
  });

  it("marks the defaulted year when there is no ?fy=", async () => {
    await home([2025, 2023]);
    const current = screen
      .getAllByRole("link")
      .find((a) => a.getAttribute("aria-current") === "page");
    expect(current?.getAttribute("href")).toMatch(/\?fy=2025$/);
  });
});
