import { Plate } from "@kyrbeis/console-kit";
import type { ReactNode } from "react";
import type { HomeStats } from "../../lib/home.js";
import { ArtImage } from "../ArtImage.js";
import { Stats } from "./Stats.js";

/** The hero: story text and stats on the left, the agent-witness Plate on the right (D8.1 to D8.3). */
export function Hero({ stats, decor }: { stats: HomeStats; decor?: ReactNode }) {
  return (
    <section className="kk-hero">
      <div className="kk-hero-text">
        <h1>
          Every move your agent made, <span className="kk-mark-sealed">carved in stone.</span>
        </h1>
        <p>
          Agent Witness writes down every tool a Kiro agent uses in this repository in a ledger
          nobody can quietly rewrite, and seals it to Bitcoin. A rewrite cannot pass undetected once
          the seal is confirmed.
        </p>
        <p className="kk-note">
          Only tool names, repo paths and hashes are kept. Your code never leaves the machine.
        </p>
        <Stats stats={stats} />
      </div>
      <div className="kk-hero-art">
        <Plate caption="Every tool call, written down.">
          <ArtImage name="agent-witness" sizes="(min-width: 900px) 520px, 100vw" preload />
        </Plate>
      </div>
      <div className="kk-hero-decor">{decor}</div>
    </section>
  );
}
