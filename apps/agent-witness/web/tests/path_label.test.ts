import { describe, expect, it } from "vitest";
import { pathLabel } from "../src/lib/pathLabel.js";
import { translateAction } from "../src/lib/translate.js";

// proves D10.1, D10.2, D10.3
describe("pathLabel", () => {
  it("path_label_no_file", () => {
    expect(pathLabel("none")).toEqual({ text: "no file", tone: "ink-soft" });
  });
  it("path_label_outside_repo", () => {
    expect(pathLabel("outside")).toEqual({
      text: "outside the repo, kept only as a hash",
      tone: "blue",
    });
  });
  it("path_label_redacted", () => {
    expect(pathLabel("redacted")).toEqual({ text: "redacted", tone: "default" });
  });
  it("returns the path for kind path", () => {
    expect(pathLabel("path", "src/a.rs")).toEqual({ text: "src/a.rs", tone: "default" });
  });
  it("maps a null path to redacted via translate", () => {
    const v = translateAction({ tool: "t", path: null, at: "x", status: "recorded" });
    expect(v.pathKind).toBe("redacted");
    expect(pathLabel(v.pathKind, v.path ?? undefined).text).toBe("redacted");
  });
});
