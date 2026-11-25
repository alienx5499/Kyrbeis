"use client";
import { useEffect, useRef } from "react";

/** The film's five pumpkins, in order. Sizes are the real pixel sizes of the files; the footer draws them at --kk-pk-scale. */
export const PUMPKINS = [
  { n: 0, width: 153, height: 147 },
  { n: 1, width: 135, height: 192 },
  { n: 2, width: 96, height: 85 },
  { n: 3, width: 203, height: 127 },
  { n: 4, width: 160, height: 152 },
] as const;

const LIT = 0.9;

/**
 * One face's flicker, as in the film: mostly lit with a soft flicker, random short dims and now
 * and then a quick double blink. The seed gives each pumpkin its own pattern.
 */
function flicker(face: HTMLElement, seed: number, timers: Set<ReturnType<typeof setTimeout>>) {
  let sd = seed;
  const r = () => {
    sd = (sd * 9301 + 49297) % 233280;
    return sd / 233280;
  };
  const after = (s: number, run: () => void) => {
    const id = setTimeout(() => {
      timers.delete(id);
      run();
    }, s * 1000);
    timers.add(id);
  };
  const fade = (s: number, opacity: number, ease = "linear") => {
    face.style.transition = `opacity ${s}s ${ease}`;
    face.style.opacity = String(opacity);
  };
  const step = () => {
    const roll = r();
    if (roll < 0.14) {
      const d = 0.07 + r() * 0.16;
      fade(0.04, 0.08 + r() * 0.2);
      after(d, () => fade(0.06, LIT));
      after(d + 0.12 + r() * 0.5, step);
    } else if (roll < 0.21) {
      for (const o of [0, 0.16]) {
        after(o, () => fade(0.03, 0.05));
        after(o + 0.07, () => fade(0.04, 0.95));
      }
      after(0.5 + r() * 0.7, step);
    } else {
      const d = 0.12 + r() * 0.3;
      fade(d, 0.72 + r() * 0.28, "ease-in-out");
      after(d, step);
    }
  };
  after(0.9 + r() * 0.6, step);
}

/** The glowing pumpkin cluster from the film's terminal scene. Decorative; still with reduced motion. */
export function FooterPumpkins({ assetBase }: { assetBase: string }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const reduce =
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (reduce || !ref.current) return;
    const timers = new Set<ReturnType<typeof setTimeout>>();
    ref.current.querySelectorAll<HTMLElement>(".kk-pumpkin-face").forEach((f, i) => {
      flicker(f, 101 + i * 37, timers);
    });
    return () => {
      for (const id of timers) clearTimeout(id);
    };
  }, []);
  return (
    <div ref={ref} className="kk-footer-pumpkins" aria-hidden="true">
      {PUMPKINS.map((p) => (
        <span
          key={p.n}
          className="kk-pumpkin"
          style={{ width: `calc(${p.width}px * var(--kk-pk-scale))` }}
        >
          <img
            src={`${assetBase}/art/pumpkins/pk${p.n}-dark.png`}
            width={p.width}
            height={p.height}
            loading="lazy"
            alt=""
          />
          <img
            className="kk-pumpkin-face"
            src={`${assetBase}/art/pumpkins/pk${p.n}-lit.png`}
            width={p.width}
            height={p.height}
            loading="lazy"
            alt=""
            style={{ opacity: LIT }}
          />
        </span>
      ))}
    </div>
  );
}
