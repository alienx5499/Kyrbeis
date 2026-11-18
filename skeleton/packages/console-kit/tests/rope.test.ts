// proves N2: the hanging lantern's rope stays bounded, never rises into the header, and settles
// back to its length (pushes are capped at 8 px a frame, as the component caps a scroll kick)
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { LINKS, makeRope, type RopePoint, ropeShape, stepRope } from "../src/halloween/rope.js";

const LENGTH = 46;
const span = (pts: RopePoint[]) => {
  let total = 0;
  for (let k = 0; k < LINKS - 1; k++) {
    const a = pts[k] as RopePoint;
    const b = pts[k + 1] as RopePoint;
    total += Math.hypot(b.x - a.x, b.y - a.y);
  }
  return total;
};

describe("rope", () => {
  it("settles straight down under the pivot", () => {
    const pts = makeRope(300, 60, LENGTH);
    (pts[LINKS - 1] as RopePoint).ox -= 12; // a push
    for (let i = 0; i < 4000; i++)
      stepRope(pts, 1 / 180, { pivot: [300, 60], length: LENGTH, held: null, tilt: 0 });
    const end = pts[LINKS - 1] as RopePoint;
    expect(Math.abs(end.x - 300)).toBeLessThan(1);
    expect(end.y).toBeGreaterThan(60 + LENGTH * 0.95);
    expect(Math.abs(ropeShape(pts, 0, 0).angle)).toBeLessThan(0.05);
  });

  it("stays bounded, never rises into the header, and settles back to its length", () => {
    fc.assert(
      fc.property(
        fc.array(
          fc.tuple(fc.double({ min: -8, max: 8, noNaN: true }), fc.integer({ min: 1, max: 20 })),
          {
            minLength: 1,
            maxLength: 20,
          },
        ),
        (pushes) => {
          const pts = makeRope(200, 50, LENGTH);
          for (const [push, steps] of pushes) {
            (pts[LINKS - 1] as RopePoint).ox -= push;
            for (let i = 0; i < steps; i++)
              stepRope(pts, 1 / 180, { pivot: [200, 50], length: LENGTH, held: null, tilt: 0 });
            expect(span(pts)).toBeLessThanOrEqual(LENGTH * 1.5);
            for (const p of pts) expect(p.y).toBeGreaterThanOrEqual(50 - 1e-9);
          }
          for (let i = 0; i < 600; i++)
            stepRope(pts, 1 / 180, { pivot: [200, 50], length: LENGTH, held: null, tilt: 0 });
          expect(span(pts)).toBeLessThanOrEqual(LENGTH * 1.02);
        },
      ),
      { numRuns: 256 },
    );
  });

  it("follows a held pumpkin", () => {
    const pts = makeRope(200, 50, LENGTH);
    for (let i = 0; i < 30; i++)
      stepRope(pts, 1 / 180, { pivot: [200, 50], length: LENGTH, held: [230, 80], tilt: 0 });
    const end = pts[LINKS - 1] as RopePoint;
    expect(end.x).toBeCloseTo(230, 0);
    expect(end.y).toBeCloseTo(80, 0);
  });
});
