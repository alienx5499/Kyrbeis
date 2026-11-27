// @vitest-environment jsdom
// proves D6.5, D11.5
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import Loading from "../src/app/loading.js";
import { indexId } from "../src/lib/index-id.js";
import { detailView } from "./detail_view.js";
import { clientOver, docUrl, FY, historyUrl, listView } from "./helpers.js";

afterEach(cleanup);

const error500 = {
  status: 500,
  body: { error: "internal", message: "Something went wrong on the server. Reload to try again." },
};

describe("invoice_states_use_kit_classes", () => {
  it("has no local States component", () => {
    expect(existsSync(resolve(process.cwd(), "src/components/States.tsx"))).toBe(false);
  });

  it("loading uses kk-card kk-state, delayed so fast pages never flash it", () => {
    render(<Loading />);
    expect(screen.getByRole("status").className).toBe("kk-card kk-state kk-state-delayed");
  });

  it("list empty uses kk-card kk-state and error uses kk-card-alarm", async () => {
    const empty = clientOver({});
    render(await listView(empty.client));
    expect(screen.getByRole("status").className).toBe("kk-card kk-state");
    cleanup();
    const bad = clientOver({ [docUrl("index", await indexId(FY))]: error500 });
    render(await listView(bad.client));
    expect(screen.getByRole("alert").className).toContain("kk-card-alarm");
    expect(document.querySelector(".card, .alarm")).toBeNull();
  });

  it("detail empty and error use the Kit classes", async () => {
    const empty = clientOver({});
    render(await detailView(empty.client));
    expect(screen.getByRole("status").className).toBe("kk-card kk-state");
    cleanup();
    const bad = clientOver({ [historyUrl()]: error500 });
    render(await detailView(bad.client));
    expect(screen.getByRole("alert").className).toContain("kk-card-alarm");
  });
});
