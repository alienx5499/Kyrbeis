// proves D5.1, D5.2, D5.3, D4.4
import { describe, expect, it } from "vitest";
import { motionCss } from "../src/css/motion.js";
import { styles } from "../src/styles.js";
import { must } from "./must.js";

const ALLOWED = [
  "kk-wobble",
  "kk-state-in",
  "kk-draw",
  "kk-spin",
  "kk-ln1",
  "kk-ln2",
  "kk-ln3",
  "kk-chisel",
  "kk-tap",
  "kk-spark",
  "kk-seal",
  "kk-blinkhalo",
  "kk-blinkface",
  "kk-dot",
  "kk-flicker",
  "kk-breathe",
  "kk-flap",
  "kk-reveal",
  "kk-bat-fly",
  "kk-bat-weave",
  "kk-pose-0",
  "kk-pose-1",
  "kk-pose-2",
];

describe("reduced_motion_disables_animation", () => {
  it("defines only the listed animations", () => {
    const names = [...styles.matchAll(/@keyframes\s+([\w-]+)/g)].map((m) => m[1]);
    expect(names.length).toBeGreaterThan(0);
    for (const name of names) expect(ALLOWED).toContain(name);
    expect(names).toContain("kk-wobble");
    expect(names).toContain("kk-draw");
  });

  it("wobbles buttons by 1.8deg over 0.35s on hover and draws the proof path in about 0.6s", () => {
    expect(motionCss).toMatch(/\.kk-btn:hover[^{]*\{[^}]*kk-wobble 0\.35s/);
    expect(motionCss).toContain("1.8deg");
    expect(motionCss).toMatch(/kk-draw 0\.6s/);
    expect(motionCss).toContain("scaleY(0)");
  });

  it("ends the whole stylesheet with the reduce block", () => {
    const blocks = [...styles.matchAll(/@media\s*\(prefers-reduced-motion:\s*reduce\)/g)];
    expect(blocks).toHaveLength(1);
    const tail = styles.slice(must(blocks[0]).index).trim();
    expect(tail).toBe(
      "@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation:none !important;transition:none !important}.kk-swarm{display:none !important}::view-transition-old(root),::view-transition-new(root){animation:none !important;mask:none}}",
    );
  });

  it("has no scroll-driven motion", () => {
    expect(styles).not.toMatch(
      /(?<!over)scroll-behavior|animation-timeline|scroll-timeline|view-timeline|IntersectionObserver/,
    );
  });
});
