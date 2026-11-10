import { canonicalPreimage, fromHex, leafHash, toHex, verifyInclusion } from "@kyrbeis/hash";
import type { PreimageInput } from "@kyrbeis/hash";
import { useEffect, useState } from "react";
import type { ApiError } from "../api.js";
import type { DigestJson, InclusionJson, RevisionJson } from "../api-types.js";
import { LiveRegion } from "../lib/liveRegion.js";
import { type FailedPart, failedMessage, findMismatch } from "../lib/mismatch.js";
import { EmptyView, ErrorView, LoadingView } from "../views/StateViews.js";
import { HexValue } from "../views/HexValue.js";

export interface ProofPathProps {
  /** canonical is checked when present (the API always sends it); leave it out only for content-free demos. */
  revision?: Pick<RevisionJson, "leaf_hash" | "seq"> & { canonical?: RevisionJson["canonical"] | PreimageInput };
  proof?: InclusionJson;
  digest?: Pick<DigestJson, "root" | "tree_size">;
  loading?: boolean;
  error?: ApiError;
}

type State = { kind: "checking" } | { kind: "verified" } | { kind: "failed"; part: FailedPart };

const VERIFIED = "Verified in your browser";

/** Recomputes an inclusion proof in the browser; never reads a server verdict (C3.6). */
async function contentLeaf(canonical: unknown): Promise<string | null> {
  try {
    return toHex(await leafHash(canonicalPreimage(canonical as PreimageInput)));
  } catch {
    return null;
  }
}

async function check(
  revision: NonNullable<ProofPathProps["revision"]>,
  proof: InclusionJson,
  digest: Pick<DigestJson, "root" | "tree_size">,
): Promise<State> {
  // The proof must be for this revision: same position, and the shown content must hash to its leaf.
  if (proof.leaf_index !== revision.seq || proof.tree_size <= revision.seq) return { kind: "failed", part: "leaf" };
  if (revision.canonical !== undefined) {
    const leaf = await contentLeaf(revision.canonical);
    if (leaf === null || leaf !== revision.leaf_hash.toLowerCase()) return { kind: "failed", part: "leaf" };
  }
  const part = findMismatch({
    revisionLeaf: revision.leaf_hash,
    proofLeaf: proof.leaf_hash,
    path: proof.path,
    root: digest.root,
    proofTreeSize: proof.tree_size,
    digestTreeSize: digest.tree_size,
  });
  if (part !== null) return { kind: "failed", part };
  try {
    const ok = await verifyInclusion(
      fromHex(proof.leaf_hash),
      {
        leaf_index: proof.leaf_index,
        tree_size: proof.tree_size,
        path: proof.path.map((node) => fromHex(node)),
      },
      fromHex(digest.root),
    );
    return ok ? { kind: "verified" } : { kind: "failed", part: "root" };
  } catch {
    return { kind: "failed", part: "root" };
  }
}

function normalized(value: string): string {
  try {
    return toHex(fromHex(value));
  } catch {
    return value;
  }
}

function Result({ state }: { state: State }) {
  if (state.kind === "checking") return <LoadingView label="Checking proof" />;
  const ok = state.kind === "verified";
  const text = ok ? VERIFIED : failedMessage(state.part);
  return (
    <div className="card">
      <p className={ok ? "status status-ok" : "status status-failed"}>{text}</p>
      <LiveRegion message={text} />
    </div>
  );
}

export function ProofPath({ revision, proof, digest, loading, error }: ProofPathProps) {
  const [state, setState] = useState<State>({ kind: "checking" });

  useEffect(() => {
    if (revision === undefined || proof === undefined || digest === undefined) return;
    let cancelled = false;
    setState({ kind: "checking" });
    void check(revision, proof, digest).then((next) => {
      if (!cancelled) setState(next);
    });
    return () => {
      cancelled = true;
    };
  }, [revision, proof, digest]);

  if (error !== undefined) return <ErrorView error={error} />;
  if (loading === true) return <LoadingView label="Loading proof" />;
  if (revision === undefined || proof === undefined || digest === undefined) {
    return <EmptyView message="No proof to check." />;
  }

  return (
    <section className="card" aria-label="Inclusion proof">
      <Result state={state} />
      <dl>
        <dt>Leaf</dt>
        <dd>
          <HexValue name="leaf" value={normalized(proof.leaf_hash)} />
        </dd>
        {proof.path.map((node, i) => (
          <div key={`${i}-${node}`}>
            <dt>Path node {i + 1}</dt>
            <dd>
              <HexValue name={`path node ${i + 1}`} value={normalized(node)} />
            </dd>
          </div>
        ))}
        <dt>Root</dt>
        <dd>
          <HexValue name="root" value={normalized(digest.root)} />
        </dd>
      </dl>
    </section>
  );
}
