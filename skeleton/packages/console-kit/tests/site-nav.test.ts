// One nav for the site and both apps, in one order, with the current section picked from any path.
import { describe, expect, it } from "vitest";
import { navCurrent, SITE_NAV } from "../src/zones.js";

describe("site nav", () => {
  it("lists the same four sections in one order", () => {
    expect(SITE_NAV.map((i) => i.label)).toEqual([
      "Home",
      "Agent Witness",
      "Invoice Trail",
      "Be the DBA",
    ]);
    expect(SITE_NAV.map((i) => i.href)).toEqual(["/", "/witness", "/invoices", "/witness/dba"]);
  });

  it("marks the section a path belongs to", () => {
    expect(navCurrent("/")).toBe("/");
    expect(navCurrent("/witness")).toBe("/witness");
    expect(navCurrent("/witness/sessions/abc")).toBe("/witness");
    expect(navCurrent("/witness/dba")).toBe("/witness/dba");
    expect(navCurrent("/invoices/invoices/DEMO-001")).toBe("/invoices");
    expect(navCurrent("/witnesses")).toBeUndefined();
    expect(navCurrent(undefined)).toBeUndefined();
  });
});
