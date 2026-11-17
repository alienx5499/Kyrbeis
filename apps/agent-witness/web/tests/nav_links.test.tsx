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
  it("marks exactly one link current on / and it is the app root under the Base_Path", () => {
    const current = header()
      .getAllByRole("link")
      .filter((a) => a.hasAttribute("aria-current"));
    expect(current).toHaveLength(1);
    expect(current[0]?.getAttribute("href")).toBe("/witness");
  });

  it("links Invoice Trail by its same-site path, with no env URL", () => {
    expect(header().getByRole("link", { name: "Invoice Trail" }).getAttribute("href")).toBe(
      "/invoices",
    );
  });
});
