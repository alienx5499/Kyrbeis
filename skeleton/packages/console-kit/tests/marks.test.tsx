// @vitest-environment jsdom
// proves D3.1, D3.2, D3.3, D3.4, D3.5, D3.6
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { marksCss } from "../src/css/marks.js";
import { Legend } from "../src/shapes/Legend.js";
import { Mark, type MarkKind } from "../src/shapes/Mark.js";
import { styles } from "../src/styles.js";

afterEach(cleanup);

const WORDS: Record<MarkKind, string> = {
  sealed: "sealed",
  waiting: "waiting",
  tampered: "tampered",
  verified: "verified",
};

describe("marks_have_text_labels (D3.5)", () => {
  for (const kind of Object.keys(WORDS) as MarkKind[]) {
    it(`${kind} carries a screen-reader word`, () => {
      const { container } = render(<Mark kind={kind}>text</Mark>);
      const sr = container.querySelector(".sr-only");
      expect(sr?.textContent?.toLowerCase()).toContain(WORDS[kind]);
      expect(container.querySelector(`.kk-mark-${kind}`)).not.toBeNull();
      expect(container.textContent).toContain("text");
    });
  }
});

describe("Legend (D3.6)", () => {
  it("shows one line naming each requested mark once", () => {
    const { container } = render(<Legend marks={["sealed", "waiting", "tampered", "verified"]} />);
    expect(container.querySelectorAll(".kk-legend")).toHaveLength(1);
    expect(container.querySelectorAll("li")).toHaveLength(4);
    for (const kind of Object.keys(WORDS))
      expect(container.querySelector(`.kk-mark-${kind}`)).not.toBeNull();
  });
});

describe("marks css (D3.1 to D3.4)", () => {
  it("draws the four marks from the spec numbers and is part of styles", () => {
    expect(styles).toContain(marksCss);
    expect(marksCss).toContain("border-radius:3px 8px 4px 9px");
    expect(marksCss).toMatch(/15%/);
    expect(marksCss).toMatch(/90%/);
    expect(marksCss).toContain("italic");
    expect(marksCss).toContain("line-through");
    expect(marksCss).toContain("3px");
    expect(marksCss).toContain("rotate(-1.5deg)");
    expect(marksCss).toContain(".kk-mark-verified");
    expect(marksCss).not.toMatch(/style=/);
  });
});
