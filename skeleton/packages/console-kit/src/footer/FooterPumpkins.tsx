"use client";
import { useEffect, useRef } from "react";
import { LIT, startFlicker } from "../halloween/flicker.js";

/** The film's five pumpkins, in order. Sizes are the real pixel sizes of the files; the footer draws them at --kk-pk-scale. */
export const PUMPKINS = [
  { n: 0, width: 153, height: 147 },
  { n: 1, width: 135, height: 192 },
  { n: 2, width: 96, height: 85 },
  { n: 3, width: 203, height: 127 },
  { n: 4, width: 160, height: 152 },
] as const;

/** The glowing pumpkin cluster from the film's terminal scene. Decorative; still with reduced motion. */
export function FooterPumpkins({ assetBase }: { assetBase: string }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const reduce =
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (reduce || !ref.current) return;
    return startFlicker(ref.current.querySelectorAll<HTMLElement>(".kk-pumpkin-face"));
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
            className="kk-pk-hole"
            src={`${assetBase}/art/pumpkins/pk${p.n}-hole.png`}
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
