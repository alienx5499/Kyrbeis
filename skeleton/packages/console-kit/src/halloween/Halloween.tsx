"use client";
import { useEffect, useState } from "react";
import { Bat } from "./Bat.js";
import { Lantern } from "./Lantern.js";

function matches(query: string): boolean {
  return typeof window.matchMedia === "function" ? window.matchMedia(query).matches : false;
}

interface Mounted {
  still: boolean;
  bat: boolean;
}

/**
 * The Halloween layer from the approved mock: a jack-o'-lantern hanging on a rope under the header,
 * and a bat that follows a fine pointer. Decorative only (N2): hidden from assistive tech, never
 * focusable, never in the way of text. Reduced motion: the lantern hangs still and the bat stays away.
 */
export function Halloween({ assetBase = "" }: { assetBase?: string }) {
  const [mounted, setMounted] = useState<Mounted | null>(null);
  useEffect(() => {
    const still = matches("(prefers-reduced-motion: reduce)");
    const fine = matches("(hover: hover) and (pointer: fine)");
    setMounted({ still, bat: fine && !still });
  }, []);
  if (mounted === null) return null;
  return (
    <div className="kk-halloween" aria-hidden="true">
      <Lantern still={mounted.still} assetBase={assetBase} />
      {mounted.bat ? <Bat /> : null}
    </div>
  );
}
