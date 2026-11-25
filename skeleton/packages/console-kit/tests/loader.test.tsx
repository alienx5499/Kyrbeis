// @vitest-environment jsdom
// proves N1
import { act, cleanup, render } from "@testing-library/react";
import fc from "fast-check";
import { afterEach, describe, expect, it, vi } from "vitest";
import { loaderCss } from "../src/css/loader.js";
import { Loader } from "../src/loader/Loader.js";
import {
  CYCLE_MS,
  FINISH_RATE,
  initialLoader,
  LOGO_LAYERS,
  type LoaderModel,
  MIN_SHOWN_MS,
  msUntilSeal,
  SEAL_SHOWN_UNTIL,
  SEALED_AT,
  stepLoader,
} from "../src/loader/loaderModel.js";
import { styles } from "../src/styles.js";

function stubMotion(reduced: boolean): void {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: reduced && query.includes("reduce"),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));
}

/** A browser renders between timers, so time moves in small steps, never one jump. */
function advance(ms: number): void {
  for (let t = 0; t < ms; t += 100) {
    act(() => {
      vi.advanceTimersByTime(100);
    });
  }
}

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("loader", () => {
  it("loader_stops_on_exact_logo", () => {
    vi.useFakeTimers();
    stubMotion(false);
    const view = render(<Loader pending={true} />);
    const stage = () => view.container.querySelector("[data-loader]") as HTMLElement | null;
    expect(stage()?.dataset.phase).toBe("running");
    advance(100);
    view.rerender(<Loader pending={false} />);
    // the current pass finishes, three times faster, until its seal lands (N1.2)
    expect(view.queryByText("Record sealed.")).toBeNull();
    advance((CYCLE_MS * SEALED_AT - 100) / FINISH_RATE + 10);
    expect(stage()?.dataset.phase).toBe("final");
    expect(view.getByText("Record sealed.")).not.toBeNull();
    const layers = [...view.container.querySelectorAll("image[data-layer]")].map(
      (i) => (i as SVGImageElement).dataset.layer,
    );
    expect(layers).toEqual([...LOGO_LAYERS]);
    advance(700);
    expect(stage()?.dataset.phase).toBe("leaving");
    advance(400);
    expect(stage()).toBeNull();
  });

  it("shows the loader from the first paint, even when the page is ready at once", () => {
    vi.useFakeTimers();
    stubMotion(false);
    const view = render(<Loader pending={true} />);
    view.rerender(<Loader pending={false} />);
    advance(1);
    expect(view.container.querySelector("[data-loader]")).not.toBeNull();
    // drawn opaque in the server HTML: no fade-in delay that lets the page paint first
    expect(loaderCss).not.toContain("kk-ldr-in");
  });

  it("loader_hidden_when_content_exists", () => {
    const view = render(<Loader pending={false} />);
    expect(view.container.querySelector("[data-loader]")).toBeNull();
  });

  it("loader_reduced_motion_has_no_animation", () => {
    vi.useFakeTimers();
    stubMotion(true);
    const view = render(<Loader pending={true} />);
    const stage = view.container.querySelector("[data-loader]") as HTMLElement;
    expect(stage.dataset.still).toBe("");
    advance(MIN_SHOWN_MS);
    view.rerender(<Loader pending={false} />);
    advance(100);
    // no pass to wait for: straight to the finished logo
    expect(view.getByText("Record sealed.")).not.toBeNull();
    // the stylesheet's final reduce block switches every animation off; data-still draws the lines
    expect(styles).toContain(loaderCss);
    expect(styles.trim().endsWith("animation:none !important;transition:none !important}}")).toBe(
      true,
    );
    expect(loaderCss).toContain(".kk-loader[data-still] .kk-ldr-ln{stroke-dashoffset:0}");
    expect(loaderCss).toContain("position: fixed");
  });

  it("two lanterns blink on their own clocks", () => {
    stubMotion(false);
    const view = render(<Loader pending={true} />);
    const pumpkins = [...view.container.querySelectorAll<SVGGElement>("[data-pumpkin]")];
    expect(pumpkins).toHaveLength(2);
    const clocks = pumpkins.map((p) => p.style.getPropertyValue("--kk-blink-delay"));
    expect(clocks.every((c) => c !== "")).toBe(true);
  });

  it("draws each lantern from the film's painted pumpkins, a different one each side", () => {
    stubMotion(false);
    const view = render(<Loader pending={true} assetBase="/zone" />);
    const pumpkins = [...view.container.querySelectorAll<SVGGElement>("[data-pumpkin]")];
    const files = pumpkins.map((p) => {
      expect(p.querySelector("circle.kk-ldr-halo")).not.toBeNull(); // the glow shows before the art loads
      const [dark, hole, face] = [...p.querySelectorAll("image")];
      expect(face?.style.opacity).toBe("0.95"); // lit on the first frame
      const href = dark?.getAttribute("href") ?? "";
      expect(hole?.getAttribute("class")).toBe("kk-pk-hole");
      expect(hole?.getAttribute("href")).toBe(href.replace("-dark", "-hole"));
      expect(href).toMatch(/^\/zone\/art\/pumpkins\/pk\d-dark\.png$/);
      expect(face?.getAttribute("class")).toBe("kk-pk-face");
      expect(face?.getAttribute("href")).toBe(href.replace("-dark", "-lit"));
      for (const img of [dark, hole, face]) {
        expect(img?.getAttribute("width")).toBe("200");
        expect(img?.getAttribute("height")).toBe("184");
      }
      return href;
    });
    expect(new Set(files).size).toBe(2);
    expect(view.container.querySelector("[data-pumpkin] svg")).toBeNull();
  });

  it("flickers each lit face at random after hydration, and keeps them lit when still", () => {
    expect(loaderCss).not.toContain("kk-blinkface");
    expect(loaderCss).not.toMatch(/\.kk-pk-face\{[^}]*animation/);
    vi.useFakeTimers();
    stubMotion(false);
    const view = render(<Loader pending={true} />);
    const faces = [...view.container.querySelectorAll<SVGElement>("image.kk-pk-face")];
    const seen = faces.map(() => new Set<string>());
    for (let k = 0; k < 60; k++) {
      act(() => {
        vi.advanceTimersByTime(100);
      });
      for (const [i, f] of faces.entries()) seen[i]?.add(f.style.opacity);
    }
    for (const s of seen) expect(s.size).toBeGreaterThan(3);
    cleanup();
    stubMotion(true);
    const still = render(<Loader pending={true} />);
    advance(3000);
    for (const f of still.container.querySelectorAll<SVGElement>("image.kk-pk-face")) {
      expect(f.style.opacity).toBe("0.95");
    }
  });
});

describe("loader model", () => {
  // proves N1.2
  it("property_loader_ends_on_the_sealed_logo", () => {
    const event = fc.oneof(
      fc.boolean().map((pending) => ({ type: "pending", pending }) as const),
      fc.constant({ type: "seal" } as const),
      fc.constant({ type: "timeout" } as const),
    );
    fc.assert(
      fc.property(fc.array(event, { maxLength: 30 }), (events) => {
        let m: LoaderModel = initialLoader(true);
        for (const e of events) {
          const next = stepLoader(m, e);
          if (m.phase === "running" && next.phase !== "running") {
            expect(e.type).toBe("seal");
            expect(m.ready).toBe(true);
          }
          m = next;
        }
        m = stepLoader(stepLoader(m, { type: "pending", pending: false }), { type: "seal" });
        m = stepLoader(stepLoader(m, { type: "timeout" }), { type: "timeout" });
        expect(m.phase).toBe("hidden");
      }),
      { numRuns: 256 },
    );
  });

  it("freezes only on a fully shown seal, never mid-fade", () => {
    expect(msUntilSeal(0)).toBeCloseTo(CYCLE_MS * SEALED_AT);
    expect(msUntilSeal(CYCLE_MS * 0.9)).toBe(0);
    // ready while the seal fades out: wait for the next pass's seal
    expect(msUntilSeal(CYCLE_MS * 0.98)).toBeCloseTo(CYCLE_MS * (0.02 + SEALED_AT));
    fc.assert(
      fc.property(fc.integer({ min: 0, max: 60_000 }), (t) => {
        const wait = msUntilSeal(t);
        expect(wait).toBeGreaterThanOrEqual(0);
        expect(wait).toBeLessThanOrEqual(CYCLE_MS);
        const f = ((t + wait) / CYCLE_MS) % 1;
        expect(f).toBeGreaterThanOrEqual(SEALED_AT - 1e-9);
        expect(f).toBeLessThanOrEqual(SEAL_SHOWN_UNTIL + 1e-9);
      }),
    );
  });

  it("swaps to the cream pillar in dark mode, like the header mark", () => {
    const view = render(<Loader pending={true} />);
    const twins = [...view.container.querySelectorAll("image[data-dark-layer]")].map((i) => [
      (i as SVGImageElement).dataset.darkLayer,
      i.getAttribute("href"),
    ]);
    expect(twins).toEqual(
      ["base", "lines", "chisel", "sparks"].map((n) => [n, `/logo/${n}-dark.png`]),
    );
    // the amber seal reads on both backgrounds, so it has no twin
    expect(view.container.querySelector('image[data-dark-layer="seal"]')).toBeNull();
    expect(loaderCss).toContain('[data-theme="dark"] .kk-ldr-lt{display:none}');
    expect(loaderCss).toContain(
      '@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-ldr-lt{display:none}',
    );
  });
});
