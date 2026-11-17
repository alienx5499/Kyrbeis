// @vitest-environment jsdom
// Verifier UI rendering (H4.4, H4.5): reasons and anchors are text, the block is shown, and an
// unreadable file gets a message. The page script is imported after its two elements exist.
import { beforeAll, describe, expect, it } from "vitest";
import type { BundleResult } from "../src/check.js";
import { must } from "./must.js";

type Ui = typeof import("../src/ui.js");
let ui: Ui;

beforeAll(async () => {
  document.body.innerHTML = '<input type="file" id="bundle-file"><div id="result"></div>';
  ui = await import("../src/ui.js");
});

function result(over: Partial<BundleResult>): BundleResult {
  return { ok: false, bundleErrors: [], revisions: [], anchor: null, ...over };
}

function render(r: BundleResult): HTMLElement {
  const out = document.createElement("div");
  ui.renderResult(r, out);
  return out;
}

describe("verifier UI", () => {
  // proves H4.4
  it("render_reason_is_text_not_html", () => {
    const evil = "<img src=x onerror=alert(1)>";
    const out = render(
      result({
        bundleErrors: [evil],
        revisions: [{ seq: 1, version: 1, status: "failed", reason: evil }],
      }),
    );
    expect(out.querySelector("img")).toBeNull();
    const shown = [...out.querySelectorAll("span.reason, p.failed")].map((n) => n.textContent);
    expect(shown).toEqual([evil, evil]);
  });

  // proves H4.5
  it("anchor_confirmed_shows_bitcoin_block", () => {
    const anchor = { state: "confirmed", bitcoin_block: 840000 };
    const out = render(result({ anchor }));
    const line = [...out.querySelectorAll("p")].find((p) =>
      p.textContent?.startsWith("Bitcoin block:"),
    );
    expect(line?.textContent).toBe("Bitcoin block: bitcoin_block: 840000");
    expect(out.querySelector("pre")?.textContent).toBe(JSON.stringify(anchor, null, 2));
  });

  // proves H4.4
  it("anchor_string_shown_verbatim", () => {
    const anchor = "<b>pending</b> &amp; waiting";
    const out = render(result({ anchor }));
    expect(out.querySelector("pre")?.textContent).toBe(anchor);
    expect(out.querySelector("b")).toBeNull();
    expect(out.textContent).not.toContain("Bitcoin block:");
  });

  // proves H4.5
  it("honest_note_requires_block_for_confirmed", () => {
    const claim = "reported as confirmed on Bitcoin";
    const noConfirm = "No confirmed anchor is reported";
    expect(ui.honestNote({ state: "confirmed", bitcoin_block: 1 })).toContain(claim);
    expect(ui.honestNote({ state: "confirmed" })).toContain(noConfirm);
    expect(ui.honestNote({ state: "confirmed" })).not.toContain(claim);
    expect(ui.honestNote({ state: "pending", bitcoin_block: 1 })).toContain(noConfirm);
    expect(ui.honestNote("confirmed")).toContain(noConfirm);
    const out = render(result({ anchor: { state: "confirmed" } }));
    expect(out.querySelector("p.note")?.textContent).toContain(noConfirm);
  });

  // proves H4.2
  it("unreadable_json_shows_message", async () => {
    const input = must(document.getElementById("bundle-file"), "input") as HTMLInputElement;
    const out = must(document.getElementById("result"), "result");
    const file = new File(["{not json"], "bundle.json", { type: "application/json" });
    Object.defineProperty(input, "files", { value: [file], configurable: true });
    input.dispatchEvent(new Event("change"));
    await new Promise((resolve) => setTimeout(resolve, 100));
    expect(out.textContent).toBe("This file is not readable JSON.");
    expect(out.querySelector("p.failed")).not.toBeNull();
  });
});
