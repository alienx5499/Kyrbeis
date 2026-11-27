import type { CSSProperties } from "react";
import { batFlock, ECHO_DEPTH, type FlockBat } from "./batFlock.js";
import { type Corner, cornerSigns } from "./corner.js";

const round = (value: number) => Math.round(value * 1000) / 1000;
const POSES = [0, 1, 2] as const;
const flock = batFlock();

type Signs = { sx: number; sy: number };

function style(
  bat: FlockBat,
  { sx, sy }: Signs,
  extraDelay: number,
  opacity: number,
  near: boolean,
): CSSProperties {
  const sideways = 6 + bat.z * 10;
  return {
    "--w": `${bat.width}px`,
    "--tx": `${round(bat.distance * bat.dx * sx)}vmax`,
    "--ty": `${round(bat.distance * bat.dy * sy)}vmax`,
    "--s0": bat.scaleFrom,
    "--s1": bat.scaleTo,
    "--rot": `${round(bat.tilt * sx * sy)}deg`,
    "--ft": `${bat.flight}s`,
    "--delay": `${round(bat.delay + extraDelay)}s`,
    "--wx": `${round(-bat.dy * sy * sideways)}px`,
    "--wy": `${round(bat.dx * sx * sideways)}px`,
    "--pose": `${bat.pose}s`,
    "--phase": `${round(-bat.pose * 4 * bat.phase)}s`,
    "--op": opacity,
    "--ink": near ? `${round(3 + bat.z * 5)}px ${round(4 + bat.z * 6)}px` : undefined,
  } as CSSProperties;
}

function Wings({ base }: { base: string }) {
  return (
    <span className="kk-bat-weave">
      {POSES.map((n) => (
        <img
          key={n}
          className={`kk-bat-pose kk-bat-pose-${n}`}
          src={`${base}/bats/bat-${n}.webp`}
          alt=""
          draggable={false}
        />
      ))}
    </span>
  );
}

/** The film's wipe: bats burst from one corner. Mounted only during a theme switch. */
export function BatSwarm({
  assetBase = "",
  corner = "bl",
}: {
  assetBase?: string;
  corner?: Corner;
}) {
  const signs = cornerSigns(corner);
  return (
    <div className="kk-swarm" data-swarm="" data-corner={corner} aria-hidden="true">
      {flock.flatMap((bat) => {
        const echoes = bat.z > ECHO_DEPTH ? [0.3, 0.12] : [];
        return [
          <span
            key={`b${bat.id}`}
            className="kk-bat-fly kk-bat-main"
            data-swarm-bat={bat.id}
            style={style(bat, signs, 0, 1, true)}
          >
            <Wings base={assetBase} />
          </span>,
          ...echoes.map((opacity) => (
            <span
              key={`e${bat.id}-${opacity}`}
              className="kk-bat-fly"
              data-swarm-echo={bat.id}
              style={style(
                bat,
                signs,
                0.028 * (0.6 + bat.z) * (opacity === 0.3 ? 1 : 2),
                opacity,
                false,
              )}
            >
              <Wings base={assetBase} />
            </span>
          )),
        ];
      })}
    </div>
  );
}
