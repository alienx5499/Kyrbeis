export const BAT_COUNT = 28;
/** Bats nearer than this depth leave trailing echoes. */
export const ECHO_DEPTH = 0.45;

export interface FlockBat {
  id: number;
  /** Depth: 0 far, 1 near. */
  z: number;
  width: number;
  /** Unit direction of flight; dy is negative because the swarm flies up. */
  dx: number;
  dy: number;
  angle: number;
  delay: number;
  flight: number;
  distance: number;
  scaleFrom: number;
  scaleTo: number;
  tilt: number;
  pose: number;
  phase: number;
}

const round = (value: number) => Math.round(value * 1000) / 1000;

/** The same flock on every call: a fixed-seed generator, never Math.random. */
export function batFlock(): FlockBat[] {
  let seed = 5;
  const next = () => {
    seed = (seed * 9301 + 49297) % 233280;
    return seed / 233280;
  };
  return Array.from({ length: BAT_COUNT }, (_, i) => {
    const z = i < 4 ? 0.15 + next() * 0.2 : next();
    const angle = 4 + next() * 82;
    const delay = i < 4 ? i * 0.035 : 0.07 + next() * 0.45;
    const flight = (0.95 - z * 0.45) * (0.8 + next() * 0.3) * 0.65;
    const phase = next();
    const rad = (angle * Math.PI) / 180;
    return {
      id: i,
      z: round(z),
      width: round(40 + z * 180),
      dx: round(Math.cos(rad)),
      dy: round(-Math.sin(rad)),
      angle: round(angle),
      delay: round(delay),
      flight: round(flight),
      distance: round(130 + z * 25),
      scaleFrom: round(0.25 + z * 0.2),
      scaleTo: round(0.9 + z * 0.9),
      tilt: round(-(angle - 45) * 0.3),
      pose: round(0.07 + z * 0.03),
      phase: round(phase),
    };
  });
}
