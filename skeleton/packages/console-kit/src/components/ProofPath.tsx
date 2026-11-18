"use client";
import type { PreimageInput } from "@kyrbeis/hash";
import { fromHex, toHex, verifyRevision } from "@kyrbeis/hash";
import { useEffect, useState } from "react";
import type { ApiError } from "../api.js";
import type { DigestJson, InclusionJson, RevisionJson } from "../api-types.js";
import { LiveRegion } from "../lib/liveRegion.js";
import { type FailedPart, failedMessage } from "../lib/mismatch.js";
import { pathSides } from "../lib/pathSides.js";
import { HexValue } from "../views/HexValue.js";
import { EmptyView, ErrorView, LoadingView } from "../views/StateViews.js";

export interface ProofPathProps {
  /** canonical is checked when present (the API always sends it); leave it out only for content-free demos. */
  revision?: Pick<RevisionJson, "leaf_hash" | "seq"> & {
    canonical?: RevisionJson["canonical"] | PreimageInput;
  };
  proof?: InclusionJson;
  digest?: Pick<DigestJson, "root" | "tree_size">;
  loading?: boolean;
  error?: ApiError;
}

type State = { kind: "checking" } | { kind: "verified" } | { kind: "failed"; part: FailedPart };

const VERIFIED = "Verified in your browser";

/** Recomputes an inclusion proof in the browser; never reads a server verdict (C3.6). */
async function check(
  revision: NonNullable<ProofPathProps["revision"]>,
  proof: InclusionJson,
  digest: Pick<DigestJson, "root" | "tree_size">,
): Promise<State> {
  // One shared rule set (T9): the hash package decides; this file only words the result.
  const part = await verifyRevision(revision, proof, digest);
  if (part === null) return { kind: "verified" };
  return { kind: "failed", part: part === "path" ? "path node" : part };
}

function normalized(value: string): string {
  try {
    return toHex(fromHex(value));
  } catch {
    return value;
  }
}

function Verdict({ state }: { state: State }) {
  if (state.kind === "checking") return <LoadingView label="Checking proof" />;
  const ok = state.kind === "verified";
  const text = ok ? VERIFIED : failedMessage(state.part);
  return (
    <div className="kk-proof-verdict">
      <p className={ok ? "status status-ok" : "status status-failed"}>{text}</p>
      <LiveRegion message={text} />
    </div>
  );
}

function Step({
  label,
  side,
  name,
  value,
}: {
  label: string;
  side?: string;
  name: string;
  value: string;
}) {
  return (
    <li className="kk-proof-step">
      <span className="kk-proof-dot" aria-hidden="true" />
      <div>
        <span className="kk-proof-label">{label}</span>
        {side !== undefined && <span className="kk-proof-side">{side}</span>}
        <HexValue name={name} value={value} />
      </div>
    </li>
  );
}

/**
 * The browser check ProofPath shows, for callers that need the verdict itself (a heading, say).
 * "none" when any of the three inputs is missing; otherwise "checking", then "verified" or "failed".
 */
export function useInclusionVerdict(
  revision: ProofPathProps["revision"],
  proof: InclusionJson | undefined,
  digest: ProofPathProps["digest"],
): "none" | "checking" | "verified" | "failed" {
  const state = useInclusionState(revision, proof, digest);
  if (revision === undefined || proof === undefined || digest === undefined) return "none";
  return state.kind;
}

function useInclusionState(
  revision: ProofPathProps["revision"],
  proof: InclusionJson | undefined,
  digest: ProofPathProps["digest"],
): State {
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
  return state;
}

export function ProofPath({ revision, proof, digest, loading, error }: ProofPathProps) {
  const state = useInclusionState(revision, proof, digest);

  if (error !== undefined) return <ErrorView error={error} />;
  if (loading === true) return <LoadingView label="Loading proof" />;
  if (revision === undefined || proof === undefined || digest === undefined) {
    return <EmptyView message="No proof to check." />;
  }

  const sides = pathSides(proof.leaf_index, proof.tree_size, proof.path.length);
  return (
    <section className="kk-card kk-proof" aria-label="Inclusion proof">
      <svg
        className="kk-proof-draw"
        viewBox="0 0 2 100"
        preserveAspectRatio="none"
        aria-hidden="true"
        focusable="false"
      >
        <path d="M1 0V100" pathLength="1" vectorEffect="non-scaling-stroke" />
      </svg>
      <ol className="kk-proof-steps">
        <Step label="Leaf" name="leaf" value={normalized(proof.leaf_hash)} />
        {proof.path.map((node, i) => (
          <Step
            // biome-ignore lint/suspicious/noArrayIndexKey: a path node's position is its identity, and the same hash can appear twice
            key={`${i}-${node}`}
            label={`Path node ${i + 1}`}
            side={`joined on the ${sides[i] ?? "right"}`}
            name={`path node ${i + 1}`}
            value={normalized(node)}
          />
        ))}
        <li className="kk-proof-step kk-proof-root">
          <span className="kk-proof-dot" aria-hidden="true" />
          <div>
            <span className="kk-proof-label">Root</span>
            <span className="kk-mark-sealed">
              <HexValue name="root" value={normalized(digest.root)} />
            </span>
          </div>
        </li>
      </ol>
      <Verdict state={state} />
    </section>
  );
}
