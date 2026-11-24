import type { CSSProperties } from "react";
import { PumpkinArt } from "../halloween/PumpkinArt.js";

export interface Blink {
  duration: string;
  delay: string;
}

interface SceneProps {
  assetBase: string;
  maskId: string;
  blinks: readonly [Blink, Blink];
}

// Custom properties inherit, so the halo and the face inside share one clock.
const blinkStyle = (b: Blink) =>
  ({ "--kk-blink-dur": b.duration, "--kk-blink-delay": b.delay }) as CSSProperties;

/** A logo layer drawn in ink and cream, with its swapped twin for dark mode (as the header mark). */
function ThemedLayer({ name, layer }: { name: string; layer: (name: string) => string }) {
  return (
    <>
      <image
        data-layer={name}
        className="kk-ldr-lt"
        href={layer(name)}
        x="0"
        y="0"
        width="1024"
        height="1024"
      />
      <image
        data-dark-layer={name}
        className="kk-ldr-dk"
        href={layer(`${name}-dark`)}
        x="0"
        y="0"
        width="1024"
        height="1024"
      />
    </>
  );
}

/** Two blinking lanterns either side of the logo being carved: chisel, lines, sparks, then the seal. */
export function LoaderScene({ assetBase, maskId, blinks }: SceneProps) {
  const layer = (name: string) => `${assetBase}/logo/${name}.png`;
  return (
    <svg className="kk-ldr-scene" viewBox="100 180 824 680" aria-hidden="true" focusable="false">
      <defs>
        <radialGradient id={`${maskId}-glow`}>
          <stop offset="0" stopColor="var(--color-amber)" stopOpacity=".55" />
          <stop offset="1" stopColor="var(--color-amber)" stopOpacity="0" />
        </radialGradient>
        <mask id={maskId} maskUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024">
          <g fill="none" stroke="white" strokeWidth="34">
            <path className="kk-ldr-ln kk-ldr-l1" d="M410 402H612" />
            <path className="kk-ldr-ln kk-ldr-l2" d="M410 463H612" />
            <path className="kk-ldr-ln kk-ldr-l3" d="M410 525H553" />
          </g>
        </mask>
      </defs>
      {([212, 812] as const).map((cx, k) => (
        <g key={cx} data-pumpkin="" style={blinkStyle(blinks[k] as Blink)}>
          <circle className="kk-ldr-halo" cx={cx} cy="765" r="150" fill={`url(#${maskId}-glow)`} />
          <svg
            x={cx - 100}
            y="666"
            width="200"
            height="184"
            viewBox="0 0 120 110"
            aria-hidden="true"
          >
            <PumpkinArt />
          </svg>
        </g>
      ))}
      <ThemedLayer name="base" layer={layer} />
      <g mask={`url(#${maskId})`}>
        <ThemedLayer name="lines" layer={layer} />
      </g>
      <g className="kk-ldr-chisel">
        <g className="kk-ldr-tap">
          <ThemedLayer name="chisel" layer={layer} />
        </g>
        <g className="kk-ldr-sparks">
          <ThemedLayer name="sparks" layer={layer} />
        </g>
      </g>
      <image
        data-layer="seal"
        className="kk-ldr-seal"
        href={layer("seal")}
        x="0"
        y="0"
        width="1024"
        height="1024"
      />
    </svg>
  );
}
