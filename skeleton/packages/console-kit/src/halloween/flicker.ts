/** How bright a carved face is when lit, from the first frame on. */
export const LIT = 0.95;

/** One change of a face: when (s after the burst starts), to what opacity, over how long (s). */
export type Step = readonly [at: number, opacity: number, fade: number];

/** A short run of steps and how long to wait before the next burst (s). */
export interface Burst {
  steps: Step[];
  length: number;
}

const between = (rand: () => number, lo: number, hi: number) => lo + rand() * (hi - lo);

/** `n` quick blinks, each off for a moment and back on, with uneven spacing. */
function blinks(rand: () => number, n: number): Step[] {
  const steps: Step[] = [];
  let t = 0;
  for (let k = 0; k < n; k++) {
    const off = between(rand, 0.05, 0.1);
    steps.push([t, between(rand, 0.02, 0.1), 0.02], [t + off, between(rand, 0.88, 1), 0.03]);
    t += off + between(rand, 0.08, 0.22);
  }
  return steps;
}

/**
 * The next thing a face does, picked at random: mostly a soft flicker at a random speed, sometimes a
 * dim of random depth, a single, double or triple blink, a rare long dark gap, or a still pause.
 */
export function burst(rand: () => number): Burst {
  const roll = rand();
  let steps: Step[];
  if (roll < 0.5) {
    steps = [[0, between(rand, 0.78, 1), between(rand, 0.08, 0.6)]];
  } else if (roll < 0.65) {
    const hold = between(rand, 0.05, 0.3);
    steps = [
      [0, between(rand, 0.12, 0.62), between(rand, 0.03, 0.09)],
      [hold, between(rand, 0.85, 1), between(rand, 0.05, 0.15)],
    ];
  } else if (roll < 0.77) {
    steps = blinks(rand, 1);
  } else if (roll < 0.85) {
    steps = blinks(rand, 2);
  } else if (roll < 0.89) {
    steps = blinks(rand, 3);
  } else if (roll < 0.93) {
    const depth = 0.03 + rand() * 0.1;
    const gap = between(rand, 0.4, 1.2);
    steps = [
      [0, depth, 0.12],
      [gap, 0.6, 0.05],
      [gap + 0.08, 0.2, 0.04],
      [gap + 0.16, LIT, 0.1],
    ];
  } else {
    return { steps: [], length: between(rand, 0.5, 2) };
  }
  const [at, , fade] = steps.at(-1) as Step;
  return { steps, length: at + fade + rand() * 0.6 };
}

/**
 * Flickers each face on its own random clock until the returned stop is called. Faces keep the
 * opacity they were rendered with until their first burst, so they start lit.
 */
export function startFlicker(
  faces: Iterable<ElementCSSInlineStyle>,
  rand: () => number = Math.random,
): () => void {
  const timers = new Set<ReturnType<typeof setTimeout>>();
  const after = (s: number, run: () => void) => {
    const id = setTimeout(() => {
      timers.delete(id);
      run();
    }, s * 1000);
    timers.add(id);
  };
  for (const face of faces) {
    const next = () => {
      const b = burst(rand);
      for (const [at, opacity, fade] of b.steps) {
        after(at, () => {
          face.style.transition = `opacity ${fade.toFixed(3)}s ease-in-out`;
          face.style.opacity = opacity.toFixed(3);
        });
      }
      after(b.length, next);
    };
    after(between(rand, 0.2, 1.5), next);
  }
  return () => {
    for (const id of timers) clearTimeout(id);
    timers.clear();
  };
}
