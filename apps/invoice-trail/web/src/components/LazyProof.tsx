"use client";
import {
  ApiError,
  Button,
  type DigestJson,
  FIXED_ERROR,
  type InclusionJson,
  ProofPath,
  type RevisionJson,
} from "@kyrbeis/console-kit";
import { useState } from "react";
import { withBase } from "../lib/basePath.js";

type State =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "done"; proof: InclusionJson }
  | { kind: "failed"; error: ApiError };

async function fetchProof(seq: number, digestId: string): Promise<InclusionJson> {
  const url = withBase(
    `/api/proof?seq=${encodeURIComponent(String(seq))}&digest=${encodeURIComponent(digestId)}`,
  );
  let res: Response;
  let body: unknown;
  try {
    res = await fetch(url, { method: "GET" });
    body = JSON.parse(await res.text());
  } catch {
    throw FIXED_ERROR;
  }
  if (!res.ok) {
    const b = (body ?? {}) as Record<string, unknown>;
    if (typeof b.error === "string" && typeof b.message === "string") {
      throw new ApiError(b.error, b.message);
    }
    throw FIXED_ERROR;
  }
  return body as InclusionJson;
}

/** Older revisions: the proof is requested only when the reader asks for it. */
export function LazyProof(props: { revision: RevisionJson; digest: DigestJson }) {
  const [state, setState] = useState<State>({ kind: "idle" });
  const load = () => {
    setState({ kind: "loading" });
    fetchProof(props.revision.seq, props.digest.id).then(
      (proof) => setState({ kind: "done", proof }),
      (e: unknown) => setState({ kind: "failed", error: e instanceof ApiError ? e : FIXED_ERROR }),
    );
  };
  if (state.kind === "idle") {
    return (
      <Button variant="secondary" onClick={load}>
        Load proof
      </Button>
    );
  }
  return (
    <ProofPath
      revision={props.revision}
      digest={props.digest}
      loading={state.kind === "loading"}
      proof={state.kind === "done" ? state.proof : undefined}
      error={state.kind === "failed" ? state.error : undefined}
    />
  );
}
