import type {
  AnchorJson,
  DigestJson,
  InclusionJson,
  RevisionJson,
} from "@kyrbeis/console-kit";
import { AnchorBadge, ProofPath } from "./ClientKit.js";
import { changedFields } from "../lib/diff.js";
import type { RevisionView } from "../lib/translate.js";
import { LazyProof } from "./LazyProof.js";

const wrap = { minWidth: 0, overflowWrap: "anywhere" } as const;

export interface NewestProof {
  proof: InclusionJson | undefined;
  anchor: AnchorJson | undefined;
}

/** One revision: who, why, when, what changed, and its proof. */
export function RevisionBlock(props: {
  view: RevisionView;
  previous: RevisionView | undefined;
  revision: RevisionJson;
  digest: DigestJson | null;
  /** Set on the newest revision only: its proof and anchor are loaded with the page. */
  newest?: NewestProof;
}) {
  const { view, digest, newest } = props;
  const fields = changedFields(props.previous?.data ?? {}, view.data);
  return (
    <li className="card" data-testid="revision-block" style={wrap}>
      <strong>Version {view.version}</strong> <span className="muted">{view.at}</span>
      <p style={{ margin: 0, ...wrap }}>Editor: {view.actor}</p>
      <p style={{ margin: 0, ...wrap }}>Reason: {view.reason ?? "none"}</p>
      <p data-testid="changed-fields" style={{ margin: 0, ...wrap }}>
        Changed: {fields.join(", ")}
      </p>
      {newest !== undefined ? (
        <>
          <ProofPath
            revision={props.revision}
            proof={newest.proof}
            digest={digest ?? undefined}
          />
          <AnchorBadge
            anchor={newest.anchor}
            expected={digest === null ? undefined : { id: digest.id, root: digest.root }}
          />
        </>
      ) : (
        digest !== null && <LazyProof revision={props.revision} digest={digest} />
      )}
    </li>
  );
}
