// When the page is ready: finish the carve fast and stay up long enough not to flicker.
import { describe, expect, it } from "vitest";
import {
  CYCLE_MS,
  exitPlan,
  FINISH_RATE,
  MIN_SHOWN_MS,
  SEALED_AT,
} from "../src/loader/loaderModel.js";

describe("exitPlan", () => {
  it("never skips: the loader is on screen from the first paint", () => {
    expect(exitPlan(0, false).wait).toBeGreaterThanOrEqual(MIN_SHOWN_MS);
    expect(exitPlan(0, true)).toEqual({ wait: MIN_SHOWN_MS, rate: 1 });
  });

  it("finishes the carve at triple speed once it has been seen", () => {
    const elapsed = 3000;
    const plan = exitPlan(elapsed, false);
    expect(plan.rate).toBe(FINISH_RATE);
    expect(plan.wait).toBeCloseTo((SEALED_AT * CYCLE_MS - elapsed) / FINISH_RATE, 5);
  });

  it("stays up at least the minimum time after it appeared", () => {
    const plan = exitPlan(50, false);
    expect(plan.wait).toBeGreaterThanOrEqual(MIN_SHOWN_MS - 50);
  });

  it("with reduced motion, leaves at once unless still inside the minimum time", () => {
    expect(exitPlan(5000, true)).toEqual({ wait: 0, rate: 1 });
    expect(exitPlan(100, true)).toEqual({ wait: MIN_SHOWN_MS - 100, rate: 1 });
  });
});
