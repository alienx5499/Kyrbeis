import type { AnchorJson, DigestJson, InclusionJson, RevisionJson } from "@kyrbeis/console-kit";
import { Card, StepNumber, Timestamp } from "@kyrbeis/console-kit";
import type { RevisionView } from "../lib/translate.js";
import { ArtImage } from "./ArtImage.js";
import { ChangedFields } from "./ChangedFields.js";
import { AnchorBadge, ProofPath } from "./ClientKit.js";
import { LazyProof } from "./LazyProof.js";

export interface NewestProof {
  proof: InclusionJson | undefined;
  anchor: AnchorJson | undefined;
}

/** One revision as a step: who, why, when, what changed, its proof and the anchor of its digest. */
export function RevisionBlock(props: {
  view: RevisionView;
  previous: RevisionView | undefined;
  revision: RevisionJson;
  digest: DigestJson | null;
  /** The anchor of the covering digest; it covers every revision up to the tip. */
  anchor: AnchorJson | undefined;
  /** Set on the newest revision only: its proof is loaded with the page. */
  newest?: NewestProof;
  step: number;
}) {
  const { view, digest, newest } = props;
  return (
    <li data-testid="revision-block" className="kk-inv-row kk-wrap">
      <Card>
        <p className="kk-wrap">
          <StepNumber n={props.step} /> <strong>Version {view.version}</strong>{" "}
          <Timestamp className="mono" iso={view.at} />
        </p>
        <p className="kk-wrap">Editor: {view.actor}</p>
        <p className="kk-wrap kk-note">Reason: {view.reason ?? "none"}</p>
        <ChangedFields previous={props.previous?.data ?? {}} current={view.data} />
        {newest !== undefined ? (
          <div id="verify">
            <ProofPath
              revision={props.revision}
              proof={newest.proof}
              digest={digest ?? undefined}
            />
          </div>
        ) : (
          digest !== null && <LazyProof revision={props.revision} digest={digest} />
        )}
        <AnchorBadge
          anchor={props.anchor}
          expected={digest === null ? undefined : { id: digest.id, root: digest.root }}
          seal={<ArtImage name="seal" sizes="96px" />}
        />
      </Card>
    </li>
  );
}
