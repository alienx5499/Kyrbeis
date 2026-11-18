/** The hanging lantern's rope as plain math (verlet links): no DOM, so it can be tested. */
export interface RopePoint {
  x: number;
  y: number;
  ox: number;
  oy: number;
  /** How much a point gives way: the pivot never moves, the heavy pumpkin barely does. */
  w: number;
}

export const LINKS = 12;
const ITER = 14;
const GRAV = 1900;
const DAMP = 0.992;

/** Rope length in px for the screen width. */
export const ropeLength = (small: boolean): number => (small ? 30 : 46);

export function makeRope(px: number, py: number, length: number): RopePoint[] {
  const seg = length / (LINKS - 1);
  return Array.from({ length: LINKS }, (_, k) => ({
    x: px + k * 0.6,
    y: py + k * seg,
    ox: px + k * 0.6,
    oy: py + k * seg,
    w: k === 0 ? 0 : k === LINKS - 1 ? 0.18 : 1,
  }));
}

export interface StepInput {
  pivot: readonly [number, number];
  length: number;
  /** Where a held pumpkin is pinned, or null. */
  held: readonly [number, number] | null;
  /** Device tilt in radians, 0 when upright. */
  tilt: number;
}

/** Advance the rope by `h` seconds: gravity, then links held at their length, never stretched. */
export function stepRope(pts: RopePoint[], h: number, input: StepInput): void {
  const seg = input.length / (LINKS - 1);
  const gx = GRAV * Math.sin(input.tilt);
  const gy = GRAV * Math.cos(input.tilt);
  const [px, py] = input.pivot;
  const head = pts[0] as RopePoint;
  head.x = head.ox = px;
  head.y = head.oy = py;
  for (let k = 1; k < LINKS; k++) {
    const p = pts[k] as RopePoint;
    const vx = (p.x - p.ox) * DAMP;
    const vy = (p.y - p.oy) * DAMP;
    p.ox = p.x;
    p.oy = p.y;
    p.x += vx + gx * h * h;
    p.y += vy + gy * h * h;
  }
  const end = pts[LINKS - 1] as RopePoint;
  if (input.held) [end.x, end.y] = input.held;
  for (let it = 0; it < ITER; it++) {
    for (let k = 0; k < LINKS - 1; k++) {
      const a = pts[k] as RopePoint;
      const b = pts[k + 1] as RopePoint;
      const wa = k === 0 ? 0 : a.w;
      const wb = input.held && k + 1 === LINKS - 1 ? 0 : b.w;
      const dx = b.x - a.x;
      const dy = b.y - a.y;
      const d = Math.hypot(dx, dy) || 1e-6;
      if (d <= seg && k + 1 !== LINKS - 1) continue; // a rope can go slack but never stretch
      const diff = (d - seg) / d / (wa + wb || 1);
      a.x += dx * diff * wa;
      a.y += dy * diff * wa;
      b.x -= dx * diff * wb;
      b.y -= dy * diff * wb;
    }
    for (let k = 1; k < LINKS; k++) {
      const p = pts[k] as RopePoint;
      if (p.y < py) p.y = py; // nothing passes up through the header
    }
  }
}

/** The rope as an SVG path, and the pumpkin's place and angle, relative to an origin. */
export function ropeShape(pts: readonly RopePoint[], ox: number, oy: number) {
  const at = (k: number) => pts[k] as RopePoint;
  let d = `M${at(0).x - ox},${at(0).y - oy}`;
  for (let k = 1; k < LINKS - 1; k++) {
    const a = at(k);
    const b = at(k + 1);
    d += ` Q${a.x - ox},${a.y - oy} ${(a.x + b.x) / 2 - ox},${(a.y + b.y) / 2 - oy}`;
  }
  const e = at(LINKS - 1);
  const f = at(LINKS - 2);
  d += ` L${e.x - ox},${e.y - oy}`;
  return { d, x: e.x - ox, y: e.y - oy, angle: Math.atan2(-(e.x - f.x), e.y - f.y) };
}
