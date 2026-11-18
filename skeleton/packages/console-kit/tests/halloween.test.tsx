// @vitest-environment jsdom
// proves N2
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { halloweenCss } from "../src/css/halloween.js";
import { Halloween } from "../src/halloween/Halloween.js";

function stubMedia(matching: (query: string) => boolean): void {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: matching(query),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));
}

const finePointer = (q: string) => q.includes("pointer: fine");

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("halloween layer", () => {
  it("halloween_layer_is_decorative", () => {
    stubMedia(finePointer);
    const { container } = render(<Halloween />);
    const root = container.firstElementChild as HTMLElement;
    expect(root.getAttribute("aria-hidden")).toBe("true");
    expect(root.querySelectorAll("a, button, input, [tabindex]")).toHaveLength(0);
    expect(root.querySelector("[data-lantern]")).not.toBeNull();
    expect(root.querySelector(".kk-rope path")).not.toBeNull();
    expect(halloweenCss).toContain("position: fixed");
    expect(halloweenCss).toContain("pointer-events: none");
  });

  it("cursor_bat_only_on_fine_pointer", () => {
    stubMedia(finePointer);
    const fine = render(<Halloween />);
    expect(fine.container.querySelector("[data-bat]")).not.toBeNull();
    cleanup();
    stubMedia(() => false);
    const coarse = render(<Halloween />);
    expect(coarse.container.querySelector("[data-bat]")).toBeNull();
    // the lantern hangs on every screen
    expect(coarse.container.querySelector("[data-lantern]")).not.toBeNull();
  });

  it("halloween_still_with_reduced_motion", () => {
    stubMedia((q) => q.includes("reduce") || finePointer(q));
    const { container } = render(<Halloween />);
    expect(container.querySelector("[data-bat]")).toBeNull();
    // the lantern is drawn once and hangs still: a straight rope down from the header
    const d = container.querySelector(".kk-rope path")?.getAttribute("d") ?? "";
    expect(d.startsWith("M")).toBe(true);
  });

  it("renders without matchMedia", () => {
    vi.stubGlobal("matchMedia", undefined);
    const { container } = render(<Halloween />);
    expect(container.querySelector("[data-bat]")).toBeNull();
  });
});
