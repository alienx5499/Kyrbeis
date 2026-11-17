"use client";
import type { ApiError } from "../api.js";
import type { DigestJson } from "../api-types.js";
import { newestFirst } from "../lib/digestPick.js";
import { HexValue } from "../views/HexValue.js";
import { EmptyView, ErrorView, LoadingView } from "../views/StateViews.js";
import { Timestamp } from "./Timestamp.js";

export interface DigestListProps {
  digests?: DigestJson[];
  loading?: boolean;
  error?: ApiError;
  /** Digest id the proof will use; the select is shown when digests exist. */
  selectedId?: string;
  onSelectDigest?: (id: string) => void;
}

function label(d: DigestJson): string {
  return `Tip ${d.tip_seq}, size ${d.tree_size}, ${d.issued_at}`;
}

export function DigestList({
  digests,
  loading,
  error,
  selectedId,
  onSelectDigest,
}: DigestListProps) {
  if (error !== undefined) return <ErrorView error={error} />;
  if (loading === true) return <LoadingView label="Loading digests" />;
  if (digests === undefined || digests.length === 0) return <EmptyView message="No digests yet." />;
  const sorted = newestFirst(digests);
  return (
    <div>
      <ul className="rows" aria-label="Digests">
        {sorted.map((d) => (
          <li key={d.id} className="kk-card">
            <span className="row">
              <span>Tip {d.tip_seq}</span>
              <span>Tree size {d.tree_size}</span>
              <Timestamp iso={d.issued_at} />
            </span>
            <HexValue name="root" value={d.root} />
          </li>
        ))}
      </ul>
      <label className="kk-field">
        Digest
        <select
          className="kk-select"
          value={selectedId ?? ""}
          onChange={(e) => onSelectDigest?.(e.target.value)}
        >
          {sorted.map((d) => (
            <option key={d.id} value={d.id}>
              {label(d)}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}
