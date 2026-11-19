/** The loader as a pure state machine (N1): no DOM, no timers. */
export type LoaderPhase = "running" | "final" | "leaving" | "hidden";

/** The five logo layers, bottom to top: the exact logo the loader stops on. */
export const LOGO_LAYERS = ["base", "lines", "chisel", "sparks", "seal"] as const;

/** One carving pass in ms; the seal has landed at this share of a pass. */
export const CYCLE_MS = 5400;
export const SEALED_AT = 0.86;

export interface LoaderModel {
  phase: LoaderPhase;
  /** True once the page content is there; the loader still finishes its current pass. */
  ready: boolean;
}

export type LoaderEvent =
  | { type: "pending"; pending: boolean }
  | { type: "seal" }
  | { type: "skip" }
  | { type: "timeout" };

export function initialLoader(pending: boolean): LoaderModel {
  return { phase: pending ? "running" : "hidden", ready: !pending };
}

/** Leaves `running` only when a pass reaches its seal while the page is ready (N1.2). */
export function stepLoader(model: LoaderModel, event: LoaderEvent): LoaderModel {
  switch (event.type) {
    case "pending":
      return model.phase === "running" ? { ...model, ready: !event.pending } : model;
    case "skip":
      return model.phase === "running" && model.ready ? { ...model, phase: "hidden" } : model;
    case "seal":
      return model.phase === "running" && model.ready ? { ...model, phase: "final" } : model;
    case "timeout":
      if (model.phase === "final") return { ...model, phase: "leaving" };
      if (model.phase === "leaving") return { ...model, phase: "hidden" };
      return model;
  }
}

/** The seal is fully shown from SEALED_AT to this share of a pass, then fades. */
export const SEAL_SHOWN_UNTIL = 0.95;

/** Ms from `elapsed` until the loader may freeze on a fully shown seal (now, or the next one). */
export function msUntilSeal(elapsed: number): number {
  const f = (elapsed / CYCLE_MS) % 1;
  if (f >= SEALED_AT && f <= SEAL_SHOWN_UNTIL) return 0;
  return (f < SEALED_AT ? SEALED_AT - f : 1 - f + SEALED_AT) * CYCLE_MS;
}

/** The loader stays invisible this long; a page ready sooner never shows it. */
export const SHOW_DELAY_MS = 400;
/** Once seen, it stays at least this long so it never flickers. */
export const MIN_SHOWN_MS = 600;
/** The rest of the carve plays this much faster once the page is ready. */
export const FINISH_RATE = 3;

export interface ExitPlan {
  /** Leave without ever being seen. */
  skip: boolean;
  /** Ms until the seal (or until the minimum time) is reached. */
  wait: number;
  /** Playback rate for the rest of the carve. */
  rate: number;
}

/** What to do when the page becomes ready `elapsed` ms after the loader started. */
export function exitPlan(elapsed: number, still: boolean): ExitPlan {
  if (elapsed < SHOW_DELAY_MS) return { skip: true, wait: 0, rate: 1 };
  const minimum = Math.max(0, SHOW_DELAY_MS + MIN_SHOWN_MS - elapsed);
  if (still) return { skip: false, wait: minimum, rate: 1 };
  return {
    skip: false,
    wait: Math.max(msUntilSeal(elapsed) / FINISH_RATE, minimum),
    rate: FINISH_RATE,
  };
}
