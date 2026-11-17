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

const base = { tool: "readFile", at: "2026-01-01T10:00:00Z", status: "recorded" };

// proves H12.3
describe("path_label_shows_each_state", () => {
  it("a string path reads as repo", () => {
    const v = translateAction({ ...base, path: "src/main.rs" });
    expect(v.pathKind).toBe("path");
    expect(v.path).toBe("src/main.rs");
  });
  it("a known path_state wins over a null path", () => {
    expect(translateAction({ ...base, path: null, path_state: "no_file" }).pathKind).toBe("none");
    expect(translateAction({ ...base, path: null, path_state: "outside_repo" }).pathKind).toBe(
      "outside",
    );
    expect(translateAction({ ...base, path: null, path_state: "redacted" }).pathKind).toBe(
      "redacted",
    );
  });
  it("a null path without path_state is an old redacted row", () => {
    expect(translateAction({ ...base, path: null }).pathKind).toBe("redacted");
  });
  it("the string [redacted] reads as redacted", () => {
    const v = translateAction({ ...base, path: "[redacted]" });
    expect(v.pathKind).toBe("redacted");
    expect(pathLabel(v.pathKind, v.path).text).toBe("redacted");
  });
  it("an unknown path_state reads as redacted and never shows the raw value", () => {
    const v = translateAction({ ...base, path: null, path_state: "secret-xyz" });
    expect(v.pathKind).toBe("redacted");
    expect(JSON.stringify(v)).not.toContain("secret-xyz");
  });
  it("labels read well and hold no em dash", () => {
    for (const k of ["none", "outside", "redacted"] as const) {
      const { text } = pathLabel(k);
      expect(text).not.toContain("\u2014");
      expect(text.length).toBeGreaterThan(0);
    }
  });
});
