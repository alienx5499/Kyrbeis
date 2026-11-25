"use client";
import { useEffect, useId, useReducer, useRef, useState } from "react";
import { startFlicker } from "../halloween/flicker.js";
import { type Blink, LoaderScene } from "./LoaderScene.js";
import { exitPlan, initialLoader, stepLoader } from "./loaderModel.js";

export interface LoaderProps {
  /** True while the page content is still loading. */
  pending: boolean;
  /** Where the app serves /public files from (its basePath); empty at the site root. */
  assetBase?: string;
}

const HOLD_MS = 700;
const FADE_MS = 300;
const STEADY: readonly [Blink, Blink] = [
  { duration: "2.6s", delay: "0s" },
  { duration: "2.6s", delay: "-1.3s" },
];

function prefersReducedMotion(): boolean {
  return typeof window.matchMedia === "function"
    ? window.matchMedia("(prefers-reduced-motion: reduce)").matches
    : false;
}

/** Each lantern blinks on its own clock, so the two never flash together. */
function randomBlink(): Blink {
  return {
    duration: `${(1.9 + Math.random() * 1.6).toFixed(2)}s`,
    delay: `${(-Math.random() * 3).toFixed(2)}s`,
  };
}

/**
 * Ms into the carving, read from the seal animation itself. The CSS starts at first paint, before
 * hydration, so a React clock would freeze the logo mid-carve. Falls back when unsupported.
 */
export function carvingElapsed(root: Element | null, fallback: number): number {
  const animations =
    root && typeof root.getAnimations === "function" ? root.getAnimations({ subtree: true }) : [];
  for (const a of animations) {
    const name = (a as Animation & { animationName?: string }).animationName;
    if (name === "kk-seal" && typeof a.currentTime === "number") return a.currentTime;
  }
  return fallback;
}

/** Speeds every running animation in the loader; unsupported browsers keep the normal speed. */
function playFaster(root: Element | null, rate: number): void {
  if (root === null || typeof root.getAnimations !== "function") return;
  for (const a of root.getAnimations({ subtree: true })) a.playbackRate = rate;
}

/**
 * The loading screen from the approved mock: the logo is carved pass after pass. Once the page is
 * ready it freezes on the next landed seal (the exact logo), says "Record sealed.", then fades (N1).
 */
export function Loader({ pending, assetBase = "" }: LoaderProps) {
  const [model, dispatch] = useReducer(stepLoader, pending, initialLoader);
  const [still, setStill] = useState(false);
  const [blinks, setBlinks] = useState(STEADY);
  const started = useRef(0);
  const rootRef = useRef<HTMLDivElement>(null);
  const maskId = `kk-ldr${useId().replace(/[^a-zA-Z0-9]/g, "")}`;

  useEffect(() => {
    started.current = performance.now();
    setStill(prefersReducedMotion());
    setBlinks([randomBlink(), randomBlink()]);
  }, []);
  useEffect(() => {
    dispatch({ type: "pending", pending });
  }, [pending]);
  // The faces are lit from the first paint; after hydration each flickers on its own random clock.
  const shown = model.phase !== "hidden";
  useEffect(() => {
    if (!shown || prefersReducedMotion() || rootRef.current === null) return;
    return startFlicker(rootRef.current.querySelectorAll<SVGElement>(".kk-pk-face"));
  }, [shown]);
  // Ready: finish the carve fast and freeze on the seal.
  useEffect(() => {
    if (model.phase !== "running" || !model.ready) return;
    const elapsed = carvingElapsed(rootRef.current, performance.now() - started.current);
    const plan = exitPlan(elapsed, still);
    if (plan.rate !== 1) playFaster(rootRef.current, plan.rate);
    const timer = setTimeout(() => dispatch({ type: "seal" }), plan.wait);
    return () => clearTimeout(timer);
  }, [model.phase, model.ready, still]);
  // One timer per phase: a phase change re-runs this effect, so a second timer here would be cleared.
  useEffect(() => {
    const wait = model.phase === "final" ? HOLD_MS : model.phase === "leaving" ? FADE_MS : null;
    if (wait === null) return;
    const timer = setTimeout(() => dispatch({ type: "timeout" }), wait);
    return () => clearTimeout(timer);
  }, [model.phase]);

  if (model.phase === "hidden") return null;
  const sealed = model.phase !== "running";
  return (
    <div
      ref={rootRef}
      className="kk-loader"
      data-loader=""
      data-phase={model.phase}
      data-still={still ? "" : undefined}
    >
      <div className="kk-ldr-stage">
        <LoaderScene assetBase={assetBase} maskId={maskId} blinks={blinks} />
      </div>
      <p className="kk-ldr-title" role="status">
        {sealed ? (
          "Record sealed."
        ) : (
          <>
            Carving the record
            <span className="kk-ldr-dots" aria-hidden="true">
              <i>.</i>
              <i>.</i>
              <i>.</i>
            </span>
          </>
        )}
      </p>
      <small className="kk-ldr-note">
        {sealed ? "opening the ledger" : "the night crew is reading the ledger"}
      </small>
    </div>
  );
}

/** Mount once in a layout. The page is ready once React has hydrated it: the content is on screen and
 * working, so the loader never waits for images to finish downloading. */
export function PageLoader({ assetBase = "" }: { assetBase?: string }) {
  const [pending, setPending] = useState(true);
  useEffect(() => setPending(false), []);
  return <Loader pending={pending} assetBase={assetBase} />;
}
