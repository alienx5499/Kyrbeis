"use client";
// Client boundary: console-kit ProofPath uses hooks and carries no "use client"
// of its own, so the whole view renders on the client from serializable props.
import { AnchorBadge, ProofPath, RevisionHistory } from "@kyrbeis/console-kit";
import type { ActionDetail } from "../lib/detail.js";

/** History, inclusion proof and anchor for one agent action. */
export function ActionDetailView({ detail }: { detail: ActionDetail }) {
  const { history, revision, digest, proof, anchor } = detail;
  const expected = digest === undefined ? undefined : { id: digest.id, root: digest.root };
  return (
    <div style={{ minWidth: 0, overflowWrap: "anywhere" }}>
      <section className="card">
        <h2>Revision history</h2>
        <RevisionHistory revisions={history} />
      </section>
      <section className="card">
        <h2>Proof</h2>
        <ProofPath revision={revision} proof={proof} digest={digest} />
      </section>
      <section className="card">
        <h2>Anchor</h2>
        <AnchorBadge anchor={anchor} expected={expected} />
      </section>
    </div>
  );
}
