"use client";
import type { ApiError } from "../api.js";
import type { RevisionJson } from "../api-types.js";
import { EmptyView, ErrorView, LoadingView } from "../views/StateViews.js";
import { Timestamp } from "./Timestamp.js";

export interface RevisionHistoryProps {
  revisions?: RevisionJson[];
  onSelect?: (revision: RevisionJson) => void;
  loading?: boolean;
  error?: ApiError;
}

const UNKNOWN = "unknown";
const NO_REASON = "No reason given";

interface RowMeta {
  actor: string;
  reason: string;
  at: string | null;
}

/** Reads actor, reason and time; a null canonical or missing meta shows "unknown" (C4.3). */
function rowMeta(revision: RevisionJson): RowMeta {
  const meta = revision.canonical?.meta;
  if (meta === undefined || meta === null) {
    return { actor: UNKNOWN, reason: UNKNOWN, at: null };
  }
  return { actor: meta.actor, reason: meta.reason ?? NO_REASON, at: meta.at };
}

function Row({
  revision,
  onSelect,
}: {
  revision: RevisionJson;
  onSelect?: (revision: RevisionJson) => void;
}) {
  const { actor, reason, at } = rowMeta(revision);
  return (
    <li
      className={
        revision.superseded
          ? "superseded kk-rev kk-rev-superseded"
          : "current kk-rev kk-rev-current"
      }
    >
      <button type="button" onClick={() => onSelect?.(revision)}>
        <span className="row">
          <strong>Version {revision.version}</strong>
          {at === null ? <span className="muted">{UNKNOWN}</span> : <Timestamp iso={at} />}
          <span>{actor}</span>
          {revision.deleted && (
            <span className="status status-failed kk-mark-tampered">
              <span aria-hidden="true">{"\u2715"}</span> Deleted
            </span>
          )}
        </span>
        <span className="muted">{reason}</span>
      </button>
    </li>
  );
}

export function RevisionHistory({ revisions, onSelect, loading, error }: RevisionHistoryProps) {
  if (error !== undefined) return <ErrorView error={error} />;
  if (loading === true) return <LoadingView label="Loading revisions" />;
  if (revisions === undefined || revisions.length === 0) {
    return <EmptyView message="No revisions yet." />;
  }
  const sorted = [...revisions].sort((a, b) => b.version - a.version);
  return (
    <ol className="rows" aria-label="Revision history">
      {sorted.map((revision) => (
        <Row key={revision.seq} revision={revision} onSelect={onSelect} />
      ))}
    </ol>
  );
}
