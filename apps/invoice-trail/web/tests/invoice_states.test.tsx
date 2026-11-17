// @vitest-environment jsdom
// proves D6.5, D11.5
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import Loading from "../src/app/loading.js";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { InvoiceList } from "../src/components/InvoiceList.js";
import { indexId } from "../src/lib/index-id.js";
import { clientOver, DOC, docUrl, FY, historyUrl, L } from "./helpers.js";

afterEach(cleanup);

const error500 = { status: 500, body: { error: "internal", message: "Something went wrong." } };

describe("invoice_states_use_kit_classes", () => {
  it("has no local States component", () => {
    expect(existsSync(resolve(process.cwd(), "src/components/States.tsx"))).toBe(false);
  });

  it("loading uses kk-card kk-state", () => {
    render(<Loading />);
    expect(screen.getByRole("status").className).toBe("kk-card kk-state");
  });

  it("list empty uses kk-card kk-state and error uses kk-card-alarm", async () => {
    const empty = clientOver({});
    render(await InvoiceList({ client: empty.client, ledgerId: L, fy: FY }));
    expect(screen.getByRole("status").className).toBe("kk-card kk-state");
    cleanup();
    const bad = clientOver({ [docUrl("index", await indexId(FY))]: error500 });
    render(await InvoiceList({ client: bad.client, ledgerId: L, fy: FY }));
    expect(screen.getByRole("alert").className).toContain("kk-card-alarm");
    expect(document.querySelector(".card, .alarm")).toBeNull();
  });

  it("detail empty and error use the Kit classes", async () => {
    const empty = clientOver({});
    render(await InvoiceDetail({ client: empty.client, ledgerId: L, id: DOC }));
    expect(screen.getByRole("status").className).toBe("kk-card kk-state");
    cleanup();
    const bad = clientOver({ [historyUrl()]: error500 });
    render(await InvoiceDetail({ client: bad.client, ledgerId: L, id: DOC }));
    expect(screen.getByRole("alert").className).toContain("kk-card-alarm");
  });
});
