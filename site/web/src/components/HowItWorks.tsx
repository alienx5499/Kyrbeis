import { Plate, StepNumber } from "@kyrbeis/console-kit";
import { ArtImage } from "./ArtImage.js";

const STEPS = [
  {
    title: "Write",
    text: "Every change is added to the journal as a new revision. Nothing is overwritten.",
  },
  {
    title: "Seal to Bitcoin",
    text: "A digest of the journal is timestamped on Bitcoin through OpenTimestamps.",
  },
  {
    title: "Verify in your browser",
    text: "Recompute the digest yourself. Once confirmed, a rewrite shows up as a finding.",
  },
];

/** The how-it-works Plate with three numbered steps (D13.4). */
export function HowItWorks() {
  return (
    <section className="kk-section" id="how-it-works">
      <h2>How it works</h2>
      <Plate caption="A record, a digest, a seal.">
        <ArtImage name="how-it-works" sizes="(min-width: 900px) 1000px, 100vw" />
      </Plate>
      <ol className="kk-steps">
        {STEPS.map((s, i) => (
          <li key={s.title}>
            <StepNumber n={i + 1} />
            <div>
              <h3>{s.title}</h3>
              <p>{s.text}</p>
            </div>
          </li>
        ))}
      </ol>
    </section>
  );
}
