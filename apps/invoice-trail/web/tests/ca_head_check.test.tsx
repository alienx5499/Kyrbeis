// @vitest-environment jsdom
// proves H2.4: the CA view checks the newest version against the ledger's head
// route, through the translation layer. No network: fake fetch from helpers.ts.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { caRoutes, clientOver, DOC, headFor, headUrl, L } from "./helpers.js";

afterEach(cleanup);
const show = async (routes: ReturnType<typeof caRoutes>) => {
  const { client, calls } = clientOver(routes);
  render(await InvoiceDetail({ client, ledgerId: L, id: DOC }));
  return calls;
};
describe("ca_view_flags_hidden_newer_revision", () => {
  it("confirms the newest version when it equals the head's", async () => {
    const calls = await show(caRoutes(3));
    expect(calls.some((c) => c.url === headUrl("dg-2"))).toBe(true);
    expect(calls.every((c) => c.method === "GET")).toBe(true);
    expect(document.body.textContent).toContain("confirmed newest with the ledger");
    expect(screen.queryByText(/Tamper detected/)).toBeNull();
  });
  it("shows the tamper alarm when the head is newer than the shown history", async () => {
    const routes = caRoutes(3);
    routes[headUrl("dg-2")] = { body: headFor(4, 3) };
    await show(routes);
    expect(document.body.textContent).toContain("Tamper detected");
    expect(document.body.textContent).toContain("Revision 4 is missing from the journal.");
    expect(document.body.textContent).not.toContain("confirmed newest with the ledger");
  });
  it("makes no head request without a covering digest", async () => {
    const calls = await show(caRoutes(2, false));
    expect(calls.some((c) => c.url.includes("/head"))).toBe(false);
  });
});
