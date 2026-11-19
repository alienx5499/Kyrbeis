// The loader times its seal from the carving animation itself, not from when React woke up.
import { describe, expect, it } from "vitest";
import { carvingElapsed } from "../src/loader/Loader.js";

const root = (animations: { animationName?: string; currentTime: number | null }[]) =>
  ({ getAnimations: () => animations }) as unknown as Element;

describe("carvingElapsed", () => {
  it("reads the seal animation's own clock", () => {
    const el = root([
      { animationName: "kk-blinkhalo", currentTime: 900 },
      { animationName: "kk-seal", currentTime: 4200 },
    ]);
    expect(carvingElapsed(el, 1000)).toBe(4200);
  });

  it("falls back when the browser cannot report it", () => {
    expect(carvingElapsed(null, 1000)).toBe(1000);
    expect(carvingElapsed(root([{ animationName: "kk-seal", currentTime: null }]), 1000)).toBe(
      1000,
    );
    expect(carvingElapsed({} as Element, 1000)).toBe(1000);
  });
});
