"use client";
import { useEffect, useId, useRef } from "react";
import { LIT, startFlicker } from "./flicker.js";
import { LINKS, makeRope, type RopePoint, ropeLength, ropeShape, stepRope } from "./rope.js";

/** Where the rope is tied: under the header, near its right edge, as in the approved mock. */
function pivotOnScreen(): [number, number] {
  const bar = document.querySelector(".kk-header")?.getBoundingClientRect();
  const small = window.innerWidth <= 640;
  const inset = small ? 95 : Math.min(140, Math.max(16, window.innerWidth * 0.09)) + 32;
  const right = bar ? bar.right : window.innerWidth;
  const bottom = bar ? bar.bottom - 1 : 56;
  return [window.screenX + right - inset, window.screenY + bottom];
}

/**
 * The hanging jack-o'-lantern: a rope of short links with a heavy pumpkin at the end. It is
 * simulated in screen pixels, so moving the window drags the top while the rest keeps its inertia.
 * Grab it, throw it, brush past it, or scroll. With reduced motion it hangs still.
 */
export function Lantern({ still, assetBase }: { still: boolean; assetBase: string }) {
  const hangRef = useRef<HTMLDivElement>(null);
  const ropeRef = useRef<SVGPathElement>(null);
  const faceRef = useRef<HTMLImageElement>(null);
  const ropeId = `kk-rope${useId().replace(/[^a-zA-Z0-9]/g, "")}`;

  useEffect(() => {
    if (still || faceRef.current === null) return;
    return startFlicker([faceRef.current]);
  }, [still]);

  useEffect(() => {
    const hang = hangRef.current;
    const rope = ropeRef.current;
    if (!hang || !rope) return;
    const small = () => window.innerWidth <= 640;
    let length = ropeLength(small());
    const [px, py] = pivotOnScreen();
    const pts: RopePoint[] = makeRope(px, py, length);
    const end = () => pts[LINKS - 1] as RopePoint;

    const render = () => {
      // Drawn relative to its layer (the header, or the fixed layer), so it moves with the header.
      const at = hang.parentElement?.getBoundingClientRect();
      const s = ropeShape(pts, window.screenX + (at?.left ?? 0), window.screenY + (at?.top ?? 0));
      rope.setAttribute("d", s.d);
      hang.style.transform = `translate(${s.x - hang.offsetWidth / 2}px, ${s.y - 2}px) rotate(${s.angle}rad)`;
    };
    const onResize = () => {
      length = ropeLength(small());
    };
    window.addEventListener("resize", onResize);

    if (still || typeof requestAnimationFrame !== "function") {
      const draw = () => {
        const [x, y] = pivotOnScreen();
        pts.forEach((p, k) => {
          p.x = x;
          p.y = y + (k * length) / (LINKS - 1);
        });
        render();
      };
      draw();
      window.addEventListener("resize", draw);
      window.addEventListener("scroll", draw, { passive: true });
      return () => {
        window.removeEventListener("resize", onResize);
        window.removeEventListener("resize", draw);
        window.removeEventListener("scroll", draw);
      };
    }

    let held: { id: number; at: [number, number] | null } | null = null;
    let tilt = 0;
    let kick = 0;
    let lastScroll = window.scrollY;
    let mx: number | null = null;
    let my: number | null = null;
    const down = (e: PointerEvent) => {
      held = { id: e.pointerId, at: null };
      hang.setPointerCapture(e.pointerId);
      hang.dataset.held = "";
    };
    const move = (e: PointerEvent) => {
      if (held && e.pointerId === held.id) {
        held.at = [window.screenX + e.clientX, window.screenY + e.clientY - 20];
      }
    };
    const up = (e: PointerEvent) => {
      if (held && e.pointerId === held.id) {
        held = null;
        delete hang.dataset.held;
      }
    };
    // A cursor brushing past pushes the pumpkin the way it was moving.
    const brush = (e: PointerEvent) => {
      if (!held && e.pointerType === "mouse" && mx !== null && my !== null) {
        const p = end();
        const cx = window.screenX + e.clientX;
        const cy = window.screenY + e.clientY;
        if (Math.hypot(cx - p.x, cy - (p.y + 26)) < 34) {
          p.ox -= (e.clientX - mx) * 0.5;
          p.oy -= (e.clientY - my) * 0.3;
        }
      }
      mx = e.clientX;
      my = e.clientY;
    };
    const scroll = () => {
      kick += window.scrollY - lastScroll;
      lastScroll = window.scrollY;
    };
    const orient = (e: DeviceOrientationEvent) => {
      if (e.gamma != null) tilt = Math.max(-1.2, Math.min(1.2, (e.gamma * Math.PI) / 180));
    };
    hang.addEventListener("pointerdown", down);
    hang.addEventListener("pointermove", move);
    hang.addEventListener("pointerup", up);
    hang.addEventListener("pointercancel", up);
    window.addEventListener("pointermove", brush, { passive: true });
    window.addEventListener("scroll", scroll, { passive: true });
    window.addEventListener("deviceorientation", orient);

    let last = performance.now();
    let frame = 0;
    const tick = (now: number) => {
      const dt = Math.min(1 / 30, (now - last) / 1000) || 1 / 60;
      last = now;
      if (kick) {
        end().ox += Math.max(-8, Math.min(8, kick * 0.08));
        kick = 0;
      }
      if (!held) end().ox += (Math.random() - 0.5) * 0.06; // faint night breeze
      const input = { pivot: pivotOnScreen(), length, held: held?.at ?? null, tilt };
      for (let i = 0; i < 3; i++) stepRope(pts, dt / 3, input);
      render();
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(frame);
      hang.removeEventListener("pointerdown", down);
      hang.removeEventListener("pointermove", move);
      hang.removeEventListener("pointerup", up);
      hang.removeEventListener("pointercancel", up);
      window.removeEventListener("pointermove", brush);
      window.removeEventListener("scroll", scroll);
      window.removeEventListener("deviceorientation", orient);
      window.removeEventListener("resize", onResize);
    };
  }, [still]);

  return (
    <>
      <svg className="kk-rope" aria-hidden="true" focusable="false">
        <defs>
          <path id={ropeId} ref={ropeRef} d="" />
        </defs>
        <use className="kk-rope-shadow" href={`#${ropeId}`} />
        <use className="kk-rope-cord" href={`#${ropeId}`} />
        <use className="kk-rope-strand" href={`#${ropeId}`} />
      </svg>
      <div className="kk-hang" ref={hangRef} data-lantern="">
        <div className="kk-hang-glow" />
        <div className="kk-hang-art">
          <img src={`${assetBase}/art/pumpkins/pk0-dark.png`} width={153} height={147} alt="" />
          <img
            className="kk-pk-hole"
            src={`${assetBase}/art/pumpkins/pk0-hole.png`}
            width={153}
            height={147}
            alt=""
          />
          <img
            ref={faceRef}
            style={{ opacity: LIT }}
            className="kk-pk-face"
            src={`${assetBase}/art/pumpkins/pk0-lit.png`}
            width={153}
            height={147}
            alt=""
          />
        </div>
      </div>
    </>
  );
}
