// @vitest-environment jsdom
// proves D7.4, D13.6, H13.5
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AppHeader } from "../src/components/AppHeader.js";

vi.mock("next/navigation", () => ({ usePathname: () => "/" }));
afterEach(cleanup);

function header() {
  render(<AppHeader />);
  return within(screen.getByRole("navigation", { name: "Main" }));
}

describe("header_links_are_same_site_paths", () => {
  it("links Be the DBA and Agent Witness by same-site paths, with no env URL", () => {
    const nav = header();
    expect(nav.getByRole("link", { name: "Be the DBA" }).getAttribute("href")).toBe("/witness/dba");
    expect(nav.getByRole("link", { name: "Agent Witness" }).getAttribute("href")).toBe("/witness");
  });

  it("marks exactly one link current on / and it is the app root under the Base_Path", () => {
    const current = header()
      .getAllByRole("link")
      .filter((a) => a.hasAttribute("aria-current"));
    expect(current).toHaveLength(1);
    expect(current[0]?.getAttribute("href")).toBe("/invoices");
  });
});
