import {
  AnchorBadge,
  anchorView,
  EmptyView,
  ProofPath,
  useInclusionVerdict,
} from "@kyrbeis/console-kit";
import type { ActionDetail } from "../../lib/detail.js";
import { ArtImage } from "../ArtImage.js";

export interface ProofSectionProps {
  detail: ActionDetail | null;
  /** The action's number in the list; null when no action is selected. */
  number: number | null;
}

const HEADINGS = {
  none: (n: number) => `Action ${n} has no proof to check yet.`,
  checking: (n: number) => `Checking action ${n}.`,
  verified: (n: number) => `Action ${n} holds.`,
  failed: (n: number) => `Action ${n} does not match.`,
} as const;

const NO_DIGEST_NOTE = "The first seal is on its way; digests are made every few minutes.";

/**
 * Section 2: the selected action's proof path with its anchor beside it (D8.7, D6.3).
 * The heading follows the browser's own check, the same one ProofPath shows. The root is
 * called "sealed in Bitcoin" only once the anchor is confirmed.
 */
export function ProofSection({ detail, number }: ProofSectionProps) {
  const verdict = useInclusionVerdict(detail?.revision, detail?.proof, detail?.digest);
  if (detail === null || number === null) {
    return (
      <section className="kk-section" id="verify" aria-labelledby="proof-title">
        <h2 id="proof-title" className="sr-only">
          Proof
        </h2>
        <EmptyView message="Pick an action to see its proof." />
      </section>
    );
  }
  const { revision, digest, proof, anchor } = detail;
  if (digest === undefined) {
    return (
      <section className="kk-section" id="verify" aria-labelledby="proof-title">
        <h2 id="proof-title">{HEADINGS[verdict](number)}</h2>
        <p>{NO_DIGEST_NOTE}</p>
      </section>
    );
  }
  const expected = { id: digest.id, root: digest.root };
  const confirmed = anchor !== undefined && anchorView(anchor, expected).height !== null;
  return (
    <section
      className="kk-section kk-split kk-split-stretch"
      id="verify"
      aria-labelledby="proof-title"
    >
      <div>
        <h2 id="proof-title">{HEADINGS[verdict](number)}</h2>
        {verdict === "failed" ? (
          <p className="status status-failed" role="alert">
            Tamper alarm: the proof for this action no longer fits the ledger digest.
          </p>
        ) : null}
        <ProofPath revision={revision} proof={proof} digest={digest} />
        <p>
          Your browser rebuilds the path from this action up to the top of the ledger, then checks
          it against the
          {confirmed
            ? " root sealed in Bitcoin."
            : " root of the ledger, which is waiting for a Bitcoin seal."}{" "}
          No server is trusted for the answer.
        </p>
      </div>
      <AnchorBadge
        anchor={anchor}
        expected={expected}
        seal={<ArtImage name="seal" sizes="160px" />}
      />
    </section>
  );
}
