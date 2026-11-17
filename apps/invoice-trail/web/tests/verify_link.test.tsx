// @vitest-environment jsdom
// proves D7.4, D11.3
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AppHeader } from "../src/components/AppHeader.js";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { caRoutes, clientOver, DOC, L } from "./helpers.js";

const path = vi.hoisted(() => ({ value: "/" }));
vi.mock("next/navigation", () => ({ usePathname: () => path.value }));
afterEach(cleanup);

const mainNav = () => within(screen.getByRole("navigation", { name: "Main" }));

describe("verify_link_has_target", () => {
  it("on the invoice page the Verify hash matches the proof area id", async () => {
    path.value = `/invoices/${DOC}`;
    const { client } = clientOver(caRoutes(2));
    render(
      <>
        <AppHeader />
        {await InvoiceDetail({ client, ledgerId: L, id: DOC })}
      </>,
    );
    const href = mainNav().getByRole("link", { name: "Verify" }).getAttribute("href") ?? "";
    const hash = href.split("#")[1] ?? "";
    expect(hash).not.toBe("");
    expect(document.getElementById(hash)).not.toBeNull();
  });

  it("on the list page, which has no proof area, there is no Verify item", () => {
    path.value = "/";
    render(<AppHeader />);
    expect(mainNav().queryByRole("link", { name: "Verify" })).toBeNull();
  });
});
