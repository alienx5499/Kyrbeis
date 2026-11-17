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
  vi.stubEnv("NEXT_PUBLIC_INVOICE_TRAIL_URL", url);
  const { AppHeader } = await import("../src/components/AppHeader.js");
  render(<AppHeader />);
  return within(screen.getByRole("navigation", { name: "Main" }));
}

describe("other_app_link_omitted_when_url_unset", () => {
  it("leaves Invoice Trail out and marks exactly one link current on /", async () => {
    const nav = await header("");
    expect(nav.queryByRole("link", { name: "Invoice Trail" })).toBeNull();
    const current = nav.getAllByRole("link").filter((a) => a.hasAttribute("aria-current"));
    expect(current).toHaveLength(1);
    expect(current[0]?.getAttribute("href")).toBe("/");
  });

  it("shows Invoice Trail with its own URL when set", async () => {
    const nav = await header("https://invoices.example");
    expect(nav.getByRole("link", { name: "Invoice Trail" }).getAttribute("href")).toBe(
      "https://invoices.example",
    );
  });
});
