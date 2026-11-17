// @vitest-environment jsdom
// proves H15.3, H15.4, H15.5
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { FindingJson, ReportJson } from "../src/api-types.js";
import { TamperAlarm } from "../src/components/TamperAlarm.js";
import { Chip } from "../src/shapes/Chip.js";
import { Legend } from "../src/shapes/Legend.js";
import { Mark, type MarkKind } from "../src/shapes/Mark.js";
import { must } from "./must.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const KINDS: MarkKind[] = ["sealed", "waiting", "tampered", "verified"];

function words(text: string): string {
  return text.replace(/\s+/g, " ").trim().toLowerCase();
}

function occurrences(text: string, phrase: string): number {
  return text.split(phrase).length - 1;
}

/** Visible text and screen-reader-only text of one element, lower-cased. */
function split(el: Element): { visible: string; hidden: string } {
  const hidden = Array.from(el.querySelectorAll(".sr-only"))
    .map((n) => n.textContent ?? "")
    .join(" ");
  const clone = el.cloneNode(true) as Element;
  for (const n of Array.from(clone.querySelectorAll(".sr-only"))) n.remove();
  return { visible: words(clone.textContent ?? ""), hidden: words(hidden) };
}

describe("legend_and_chips_announce_once (H15.4)", () => {
  it("names each legend entry once, whatever the mark", () => {
    const { container } = render(<Legend marks={KINDS} />);
    const items = Array.from(container.querySelectorAll("li"));
    expect(items).toHaveLength(4);
    for (const li of items) {
      const { visible, hidden } = split(li);
      const all = words(li.textContent ?? "");
      expect(visible.length).toBeGreaterThan(0);
      expect(occurrences(all, visible), `"${all}"`).toBe(1);
      const word = hidden.replace(/[()]/g, "").trim();
      if (word !== "") expect(occurrences(all, word), `"${all}"`).toBe(1);
    }
  });

  it("a mark whose own text already holds its word adds no second word", () => {
    for (const kind of ["sealed", "waiting"] as const) {
      const text = kind === "sealed" ? "sealed to Bitcoin" : "waiting for a seal";
      const { container, unmount } = render(<Mark kind={kind}>{text}</Mark>);
      expect(occurrences(words(container.textContent ?? ""), text.toLowerCase())).toBe(1);
      unmount();
    }
  });

  it("a mark with other visible text still carries its word once", () => {
    const { container } = render(<Mark kind="waiting">2026-01-02 10:00</Mark>);
    const { visible, hidden } = split(container);
    expect(visible).toBe("2026-01-02 10:00");
    expect(hidden).toContain("waiting for a seal");
    expect(occurrences(words(container.textContent ?? ""), "waiting for a seal")).toBe(1);
  });

  it("a chip announces its mark word once and keeps the state in aria-pressed only", () => {
    render(
      <Chip pressed>
        <Mark kind="sealed">session one</Mark>
      </Chip>,
    );
    const chip = screen.getByRole("button");
    const text = words(chip.textContent ?? "");
    expect(occurrences(text, "sealed to bitcoin")).toBe(1);
    expect(text).not.toMatch(/pressed|selected/);
    expect(chip.getAttribute("aria-pressed")).toBe("true");
  });
});

function altered(): FindingJson {
  return {
    kind: "revision_altered",
    seq: 4711,
    table: "invoices",
    document_id: "doc-alpha",
    version: 3,
    expected_leaf: "aa".repeat(32),
    actual_leaf: "bb".repeat(32),
  } as unknown as FindingJson;
}

function alarm(): ReportJson {
  return { findings: [altered()], incomplete: [], truncated: false, clean: false, complete: true };
}

describe("warning_glyph_is_mark_or_text (H15.5)", () => {
  it("shows the tamper title as text or the tampered Mark, never a bare warning glyph", () => {
    const { container } = render(<TamperAlarm report={alarm()} />);
    const title = must(container.querySelector(".kk-alarm-title"), "alarm title");
    const text = title.textContent ?? "";
    expect(text).toContain("Tamper detected");
    expect(text).not.toMatch(/[\u26A0\u2600-\u27BF\u{1F300}-\u{1FAFF}]/u);
  });

  it("negative: a title with a bare warning glyph is detected by the same check", () => {
    const { container } = render(
      <p className="kk-alarm-title">
        <span aria-hidden="true">{"\u26A0"}</span> Tamper detected
      </p>,
    );
    expect(container.textContent).toMatch(/[\u26A0\u2600-\u27BF]/u);
  });
});

describe("expected_leaf_has_sr_word_and_is_copyable (H15.3)", () => {
  it("gives the struck expected leaf a screen-reader word", () => {
    const { container } = render(<TamperAlarm report={alarm()} />);
    const li = must(container.querySelector("li"));
    const struck = must(li.querySelector(".kk-mark-tampered"), "struck expected_leaf");
    expect(struck.getAttribute("title")).toBe("aa".repeat(32));
    const scope = struck.parentElement ?? li;
    const sr = Array.from(scope.querySelectorAll(".sr-only"))
      .map((n) => n.textContent ?? "")
      .join(" ");
    expect(sr).toMatch(/expected/i);
    expect(sr).toMatch(/struck|replaced|no longer/i);
  });

  it("has a copy button for the expected leaf that copies the full hash", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    render(<TamperAlarm report={alarm()} />);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Copy expected_leaf" }));
    });
    expect(writeText).toHaveBeenCalledWith("aa".repeat(32));
  });

  it("keeps actual_leaf unstruck and copyable", () => {
    const { container } = render(<TamperAlarm report={alarm()} />);
    const actual = must(container.querySelector("code.kk-hex:not(.kk-mark-tampered)"));
    expect(actual.getAttribute("title")).toBe("bb".repeat(32));
    expect(actual.closest(".kk-mark-tampered")).toBeNull();
    expect(screen.getByRole("button", { name: "Copy actual_leaf" })).not.toBeNull();
  });
});
