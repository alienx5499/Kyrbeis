// @vitest-environment jsdom
// proves H15.6
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { caRoutes, clientOver, DOC, L } from "./helpers.js";

afterEach(cleanup);

const ISO = /\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/** True when every time element keeps the ISO value in dateTime and shows other text. */
function allReadable(root: ParentNode, minimum: number): boolean {
  const found = [...root.querySelectorAll("time")];
  return (
    found.length >= minimum &&
    found.every((t) => ISO.test(t.getAttribute("datetime") ?? "") && !ISO.test(t.textContent ?? ""))
  );
}

describe("iso_shown_as_readable_time_element", () => {
  it("shows each revision time as a readable time element", async () => {
    const { client } = clientOver(caRoutes(3));
    const { container } = render(await InvoiceDetail({ client, ledgerId: L, id: DOC }));
    expect(allReadable(container, 3)).toBe(true);
    expect(container.textContent).not.toMatch(ISO);
  });

  it("negative: a bare ISO span and a raw ISO time element are not readable", () => {
    const bare = document.createElement("div");
    bare.innerHTML = '<span class="mono">2026-04-02T10:00:00Z</span>';
    expect(allReadable(bare, 1)).toBe(false);
    const raw = document.createElement("div");
    raw.innerHTML = '<time datetime="2026-04-02T10:00:00Z">2026-04-02T10:00:00Z</time>';
    expect(allReadable(raw, 1)).toBe(false);
  });
});
