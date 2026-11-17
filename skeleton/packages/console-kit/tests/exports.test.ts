// proves D6.5
import { describe, expect, it } from "vitest";
import type { MarkKind } from "../src/index.js";
import * as kit from "../src/index.js";

const exported: Record<string, unknown> = { ...kit };

describe("console-kit index exports (D6.5)", () => {
  it("exports the shapes, marks, hex helpers and state views", () => {
    for (const name of [
      "Card",
      "Button",
      "Chip",
      "Plate",
      "Legend",
      "StepNumber",
      "Mark",
      "HexValue",
      "shortHash",
      "EmptyView",
      "LoadingView",
      "ErrorView",
      "SiteHeader",
    ] as const) {
      expect(typeof exported[name], name).toBe("function");
    }
  });

  it("exports the MarkKind type", () => {
    const kind: MarkKind = "sealed";
    expect(kind).toBe("sealed");
  });
});
