// @vitest-environment jsdom
// proves N2
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { baseCss } from "../src/css/base.js";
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

  it("hangs one of the film's painted pumpkins, lit on the first frame, with a dark carved hole", () => {
    stubMedia(() => false);
    const { container } = render(<Halloween assetBase="/zone" />);
    const lantern = container.querySelector("[data-lantern]") as HTMLElement;
    expect(lantern.querySelector("svg")).toBeNull();
    const [dark, hole, face] = [...lantern.querySelectorAll("img")];
    expect(dark?.getAttribute("src")).toBe("/zone/art/pumpkins/pk0-dark.png");
    expect(hole?.getAttribute("src")).toBe("/zone/art/pumpkins/pk0-hole.png");
    expect(hole?.className).toBe("kk-pk-hole");
    expect(face?.getAttribute("src")).toBe("/zone/art/pumpkins/pk0-lit.png");
    expect(face?.className).toBe("kk-pk-face");
    expect(face?.style.opacity).toBe("0.95");
    for (const img of [dark, hole, face]) {
      expect(img?.getAttribute("alt")).toBe("");
      expect(Number(img?.getAttribute("width"))).toBeGreaterThan(0);
      expect(Number(img?.getAttribute("height"))).toBeGreaterThan(0);
    }
    expect(halloweenCss).not.toContain("kk-flicker");
  });

  it("flickers the lantern's face at random, and keeps it lit with reduced motion", () => {
    vi.useFakeTimers();
    stubMedia(() => false);
    const moving = render(<Halloween />);
    const face = () => moving.container.querySelector<HTMLElement>(".kk-pk-face");
    const seen = new Set<string>();
    for (let k = 0; k < 60; k++) {
      act(() => {
        vi.advanceTimersByTime(100);
      });
      seen.add(face()?.style.opacity ?? "");
    }
    expect(seen.size).toBeGreaterThan(3);
    cleanup();
    stubMedia((q) => q.includes("reduce"));
    const still = render(<Halloween />);
    act(() => {
      vi.advanceTimersByTime(5000);
    });
    expect(still.container.querySelector<HTMLElement>(".kk-pk-face")?.style.opacity).toBe("0.95");
    vi.useRealTimers();
  });

  it("draws the rope as twisted strands over a darker cord with a soft shadow", () => {
    stubMedia(() => false);
    const { container } = render(<Halloween />);
    const path = container.querySelector(".kk-rope defs path") as SVGPathElement;
    const uses = [...container.querySelectorAll(".kk-rope use")];
    expect(uses.map((u) => u.getAttribute("class"))).toEqual([
      "kk-rope-shadow",
      "kk-rope-cord",
      "kk-rope-strand",
    ]);
    for (const u of uses) expect(u.getAttribute("href")).toBe(`#${path.id}`);
    expect(halloweenCss).toMatch(/\.kk-rope-strand\{[^}]*stroke-dasharray:/);
    expect(halloweenCss).toMatch(/\.kk-rope-cord\{[^}]*stroke:var\(--color-text\)/);
    expect(halloweenCss).toMatch(/\.kk-rope-shadow\{[^}]*transform:translate/);
    expect(halloweenCss).toMatch(/\.kk-rope use\{[^}]*stroke-linecap:round/);
  });

  it("ties the lantern's rope to the header, so they always move together", () => {
    stubMedia(() => false);
    const { container } = render(
      <>
        <header className="kk-header" />
        <Halloween />
      </>,
    );
    const header = container.querySelector(".kk-header") as HTMLElement;
    const layer = header.querySelector(".kk-lantern-layer") as HTMLElement;
    expect(layer.getAttribute("aria-hidden")).toBe("true");
    expect(layer.querySelector("[data-lantern]")).not.toBeNull();
    expect(layer.querySelector(".kk-rope")).not.toBeNull();
    expect(container.querySelector(".kk-halloween [data-lantern]")).toBeNull();
    // no rubber-band bounce that would pull the page away from a fixed layer
    expect(baseCss).toContain("html,body{overscroll-behavior-y:none}");
    expect(halloweenCss).toMatch(
      /\.kk-lantern-layer\{position:absolute;left:0;top:0;width:100%;height:100vh;overflow:clip;pointer-events:none/,
    );
  });

  it("renders without matchMedia", () => {
    vi.stubGlobal("matchMedia", undefined);
    const { container } = render(<Halloween />);
    expect(container.querySelector("[data-bat]")).toBeNull();
  });
});
