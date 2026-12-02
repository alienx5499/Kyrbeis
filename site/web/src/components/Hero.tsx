import { Button, Plate } from "@kyrbeis/console-kit";
import type { ReactNode } from "react";
import { ArtImage } from "./ArtImage.js";

/** The hero: story text and the danger button, with the hero Plate (D13.2). */
export function Hero({ dbaHref, decor }: { dbaHref: string | null; decor?: ReactNode }) {
  return (
    <section className="kk-hero">
      <div className="kk-hero-text">
        <h1>A record nobody can quietly rewrite.</h1>
        <p>
          Kyrbeis keeps an append-only ledger on plain Postgres and seals each digest to Bitcoin.
          Once a seal is confirmed, history cannot change without being detected, and anyone can
          check it.
        </p>
        {dbaHref === null ? (
          <p className="kk-note">Be the DBA: not deployed yet</p>
        ) : (
          <Button href={dbaHref} variant="danger">
            Be the DBA
          </Button>
        )}
      </div>
      <div className="kk-hero-art">
        <Plate caption="Write it down. Seal it. Check it.">
          <ArtImage name="hero" sizes="(min-width: 900px) 520px, 100vw" preload />
        </Plate>
      </div>
      <div className="kk-hero-decor">{decor}</div>
    </section>
  );
}
