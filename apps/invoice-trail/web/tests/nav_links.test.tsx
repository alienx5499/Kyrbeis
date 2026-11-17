// @vitest-environment jsdom
// proves D7.4, D13.6
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("next/navigation", () => ({ usePathname: () => "/" }));
beforeEach(() => vi.resetModules());
afterEach(() => {
  cleanup();
  vi.unstubAllEnvs();
});

async function header(url: string) {
  vi.stubEnv("NEXT_PUBLIC_AGENT_WITNESS_URL", url);
  const { AppHeader } = await import("../src/components/AppHeader.js");
  render(<AppHeader />);
  return within(screen.getByRole("navigation", { name: "Main" }));
}

describe("dba_link_absent_without_witness_url", () => {
  it("drops Be the DBA when the Agent Witness URL is unset", async () => {
    const nav = await header("");
    expect(nav.queryByRole("link", { name: "Be the DBA" })).toBeNull();
  });

  it("links Be the DBA to the Agent Witness /dba page when the URL is set", async () => {
    const nav = await header("https://witness.example/");
    expect(nav.getByRole("link", { name: "Be the DBA" }).getAttribute("href")).toBe(
      "https://witness.example/dba",
    );
  });
});

describe("other_app_link_omitted_when_url_unset", () => {
  it("leaves Agent Witness out and marks exactly one link current on /", async () => {
    const nav = await header("");
    expect(nav.queryByRole("link", { name: "Agent Witness" })).toBeNull();
    const current = nav.getAllByRole("link").filter((a) => a.hasAttribute("aria-current"));
    expect(current).toHaveLength(1);
    expect(current[0]?.getAttribute("href")).toBe("/");
  });

  it("shows Agent Witness with its own URL when set", async () => {
    const nav = await header("https://witness.example");
    expect(nav.getByRole("link", { name: "Agent Witness" }).getAttribute("href")).toBe(
      "https://witness.example",
    );
  });
});
