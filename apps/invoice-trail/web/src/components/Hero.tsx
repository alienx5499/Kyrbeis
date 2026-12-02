import { Plate } from "@kyrbeis/console-kit";
import { ArtImage } from "./ArtImage.js";

/** The business-view hero: the question on the left, the invoice-trail Plate on the right (D11.1). */
export function Hero() {
  return (
    <section className="kk-hero">
      <div className="kk-hero-text">
        <h1>
          Who changed <span className="kk-mark-sealed">this invoice?</span>
        </h1>
        <p>
          Every edit and cancellation is written down in a ledger nobody can quietly rewrite, and
          sealed to Bitcoin. A rewrite cannot pass undetected once the seal is confirmed.
        </p>
      </div>
      <div className="kk-hero-art">
        <Plate caption="Every edit, written down.">
          <ArtImage name="invoice-trail" sizes="(min-width: 900px) 520px, 100vw" preload />
        </Plate>
      </div>
    </section>
  );
}
