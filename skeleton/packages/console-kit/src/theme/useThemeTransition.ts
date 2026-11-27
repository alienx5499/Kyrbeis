"use client";
import { useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { type Corner, cornerAt, pickCorner } from "../halloween/corner.js";

const SWARM_BACKSTOP_MS = 1200;
const REDUCE_QUERY = "(prefers-reduced-motion: reduce)";

/** Runs a theme change inside the bat-swarm view transition, from a random corner each time.
 * Reduced motion and browsers without view transitions get the instant change. */
export function useThemeTransition(assetBase: string) {
  const [swarm, setSwarm] = useState(false);
  const [corner, setCorner] = useState<Corner>("bl");
  const lastCorner = useRef<Corner | null>(null);
  const preloaded = useRef(false);
  const backstop = useRef(0);
  useEffect(() => () => window.clearTimeout(backstop.current), []);

  const preload = () => {
    if (preloaded.current) return;
    preloaded.current = true;
    for (const n of [0, 1, 2]) new Image().src = `${assetBase}/bats/bat-${n}.webp`;
  };

  const run = (change: () => void) => {
    window.clearTimeout(backstop.current);
    const calm = typeof window.matchMedia === "function" && window.matchMedia(REDUCE_QUERY).matches;
    if (typeof document.startViewTransition !== "function" || calm) {
      change();
      return;
    }
    const from = pickCorner(lastCorner.current);
    lastCorner.current = from;
    // The reveal circle in motion.ts reads this; the view-transition pseudo-elements inherit it from <html>.
    document.documentElement.style.setProperty("--kk-at", cornerAt(from));
    const transition = document.startViewTransition(() => {
      // Flush so the new theme and the swarm are both in the DOM when the new snapshot is taken.
      flushSync(() => {
        change();
        setCorner(from);
        setSwarm(true);
      });
    });
    const stop = () => setSwarm(false);
    transition?.finished?.then(stop, stop);
    backstop.current = window.setTimeout(stop, SWARM_BACKSTOP_MS);
  };

  return { swarm, corner, preload, run };
}
