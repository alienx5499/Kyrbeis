"use client";
import { useEffect, useRef } from "react";

/** The cursor bat from the approved mock: follows the pointer, flaps while moving, folds its wings at rest. */
export function Bat() {
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const bat = ref.current;
    if (!bat || typeof requestAnimationFrame !== "function") return;
    let tx = window.innerWidth / 2;
    let ty = window.innerHeight / 2;
    let x = tx;
    let y = ty;
    let idle = 0;
    const move = (e: PointerEvent) => {
      tx = e.clientX + 18;
      ty = e.clientY + 14;
      idle = 0;
      bat.dataset.on = "";
    };
    const leave = () => {
      delete bat.dataset.on;
    };
    window.addEventListener("pointermove", move, { passive: true });
    document.addEventListener("pointerleave", leave);
    let frame = 0;
    const tick = () => {
      const dx = tx - x;
      const dy = ty - y;
      x += dx * 0.12;
      y += dy * 0.12;
      idle++;
      const moving = Math.hypot(dx, dy) > 1.5;
      bat.dataset.mode = moving || idle < 40 ? "fly" : "rest";
      const tilt = Math.max(-25, Math.min(25, dx * 0.6));
      bat.style.transform = `translate(${x}px, ${y}px) rotate(${tilt}deg)`;
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("pointermove", move);
      document.removeEventListener("pointerleave", leave);
    };
  }, []);
  return (
    <span className="kk-bat" ref={ref} data-bat="" aria-hidden="true">
      <svg viewBox="0 0 64 30" aria-hidden="true" focusable="false">
        <path
          d="M32 10c-2-4-3-5-3-7l3 3 3-3c0 2-1 3-3 7 6-1 10-4 13-8 2 4 6 6 10 6-3 2-5 6-5 11-3-3-6-3-9-1-2-3-5-4-9-3-4-1-7 0-9 3-3-2-6-2-9 1 0-5-2-9-5-11 4 0 8-2 10-6 3 4 7 7 13 8z"
          fill="currentColor"
        />
      </svg>
    </span>
  );
}
