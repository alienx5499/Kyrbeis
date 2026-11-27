"use client";
import { useEffect, useRef } from "react";
import { BAT_PATH } from "./batPath.js";

export { BAT_PATH };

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
        <path d={BAT_PATH} fill="currentColor" />
      </svg>
    </span>
  );
}
