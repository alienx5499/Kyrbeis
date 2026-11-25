// @vitest-environment jsdom
// Every carved pumpkin face shares one random flicker: soft flicker, dims, single to triple blinks,
// rare long dark gaps and pauses, never in step with another face.
import { afterEach, describe, expect, it, vi } from "vitest";
import { burst, LIT, startFlicker } from "../src/halloween/flicker.js";

/** A random source that returns the given values, then 0.5 forever. */
const seq =
  (...values: number[]) =>
  () =>
    values.length > 0 ? (values.shift() as number) : 0.5;

const offs = (b: ReturnType<typeof burst>) => b.steps.filter(([, o]) => o < 0.15).length;

afterEach(() => {
  vi.useRealTimers();
});

describe("flicker bursts", () => {
  it("starts lit at 0.95", () => {
    expect(LIT).toBe(0.95);
  });

  it("soft-flickers within the lit range at a random speed", () => {
    const b = burst(seq(0.1));
    expect(b.steps).toHaveLength(1);
    const [, opacity, fade] = b.steps[0] ?? [0, 0, 0];
    expect(opacity).toBeGreaterThanOrEqual(0.78);
    expect(fade).toBeGreaterThan(0);
  });

  it("blinks once, twice or three times", () => {
    expect(offs(burst(seq(0.7)))).toBe(1);
    expect(offs(burst(seq(0.8)))).toBe(2);
    expect(offs(burst(seq(0.87)))).toBe(3);
  });

  it("now and then goes dark for 0.4 to 1.2s before it sputters back", () => {
    for (const r of [0, 0.999]) {
      const b = burst(seq(0.9, 0.5, r));
      expect(b.steps[0]?.[1]).toBeLessThan(0.15);
      const relight = b.steps.find(([at, o]) => at > 0 && o > 0.15);
      expect(relight?.[0]).toBeGreaterThanOrEqual(0.4);
      expect(relight?.[0]).toBeLessThanOrEqual(1.2);
    }
  });

  it("always ends lit, in time order, and lasts as long as its last step", () => {
    for (let k = 0; k < 2000; k++) {
      const b = burst(Math.random);
      const ats = b.steps.map(([at]) => at);
      expect(ats).toEqual([...ats].sort((x, y) => x - y));
      for (const [, o, fade] of b.steps) {
        expect(o).toBeGreaterThanOrEqual(0);
        expect(o).toBeLessThanOrEqual(1);
        expect(fade).toBeGreaterThan(0);
      }
      const last = b.steps.at(-1);
      if (last !== undefined) {
        expect(last[1]).toBeGreaterThanOrEqual(0.78);
        expect(b.length).toBeGreaterThanOrEqual(last[0] + last[2]);
      }
      expect(b.length).toBeGreaterThan(0);
    }
  });
});

describe("startFlicker", () => {
  it("runs each face on its own random clock and stops cleanly", () => {
    vi.useFakeTimers();
    const faces = Array.from({ length: 5 }, () => document.createElement("span"));
    const stop = startFlicker(faces);
    const series: string[][] = faces.map(() => []);
    for (let k = 0; k < 300; k++) {
      vi.advanceTimersByTime(50);
      faces.forEach((f, i) => {
        series[i]?.push(f.style.opacity);
      });
    }
    expect(new Set(series.map((s) => s.join())).size).toBe(5);
    for (const s of series) expect(new Set(s).size).toBeGreaterThan(5);
    expect(vi.getTimerCount()).toBeGreaterThan(0);
    stop();
    expect(vi.getTimerCount()).toBe(0);
  });

  it("differs from one visit to the next", () => {
    vi.useFakeTimers();
    const run = () => {
      const f = document.createElement("span");
      const stop = startFlicker([f]);
      const s: string[] = [];
      for (let k = 0; k < 100; k++) {
        vi.advanceTimersByTime(50);
        s.push(f.style.opacity);
      }
      stop();
      return s.join();
    };
    expect(run()).not.toBe(run());
  });
});
