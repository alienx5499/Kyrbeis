import type { ReactNode } from "react";
import type { ApiError } from "../api.js";
import type { AnchorJson } from "../api-types.js";
import { isHex64 } from "../lib/hex.js";
import { blockUrl } from "../lib/links.js";
import { LiveRegion } from "../lib/liveRegion.js";
import { EmptyView, ErrorView, LoadingView } from "../views/StateViews.js";

export interface AnchorBadgeProps {
  anchor?: AnchorJson;
  loading?: boolean;
  error?: ApiError;
  /** The digest on screen; when given, "Confirmed" needs the anchor to be for this digest. */
  expected?: ExpectedDigest;
  /** Optional seal picture; a drawn CSS circle shows when absent. */
  seal?: ReactNode;
}

export interface ExpectedDigest {
  id: string;
  root: string;
}

export interface AnchorView {
  tone: "neutral" | "success" | "failed";
  text: string;
  href: string | null;
  /** The Bitcoin block height, only for a valid confirmed anchor. */
  height: number | null;
}

const BAD_RESULT = "Anchor failed: the Bitcoin block height or hash is missing or invalid";
const OTHER_DIGEST = "Anchor failed: this anchor is for a different digest";

/**
 * Pure view of an anchor. The word "Confirmed" appears only in the branch where the
 * height is a safe integer and the block hash is 64 hex characters (C5.3 to C5.5).
 */
export function anchorView(anchor: AnchorJson, expected?: ExpectedDigest): AnchorView {
  if (
    expected !== undefined &&
    (anchor.digest_id !== expected.id || anchor.root.toLowerCase() !== expected.root.toLowerCase())
  ) {
    return { tone: "failed", text: OTHER_DIGEST, href: null, height: null };
  }
  switch (anchor.state) {
    case "requested":
      return { tone: "neutral", text: "Anchor requested", href: null, height: null };
    case "pending":
      return { tone: "neutral", text: "Anchor pending", href: null, height: null };
    case "failed":
      return { tone: "failed", text: "Anchor failed", href: null, height: null };
    case "confirmed": {
      const { bitcoin_height: height, bitcoin_block_hash: hash } = anchor;
      if (Number.isSafeInteger(height) && typeof hash === "string" && isHex64(hash)) {
        return {
          tone: "success",
          text: `Confirmed at block ${height}`,
          href: blockUrl(hash),
          height,
        };
      }
      return { tone: "failed", text: BAD_RESULT, href: null, height: null };
    }
    default:
      return { tone: "failed", text: BAD_RESULT, href: null, height: null };
  }
}

const ICONS = { neutral: "\u29D7", success: "\u2713", failed: "\u2715" } as const;
const CLASSES = {
  neutral: "status status-pending",
  success: "status status-ok",
  failed: "status status-failed",
} as const;

export function AnchorBadge({ anchor, loading, error, expected, seal }: AnchorBadgeProps) {
  if (error !== undefined) return <ErrorView error={error} />;
  if (loading === true) return <LoadingView label="Loading anchor" />;
  if (anchor === undefined) return <EmptyView message="No anchor yet." />;

  const view = anchorView(anchor, expected);
  const waiting = anchor.state === "requested" || anchor.state === "pending";
  return (
    <div className="kk-card kk-anchor">
      <div className="kk-seal">
        {seal ?? (
          <span
            className={waiting ? "kk-seal-circle kk-seal-pending" : "kk-seal-circle kk-seal-wax"}
            aria-hidden="true"
          />
        )}
        {view.height !== null && <code className="kk-block">{view.height}</code>}
      </div>
      {waiting && view.tone === "neutral" && <p className="kk-mark-waiting">waiting for a seal</p>}
      <p className={CLASSES[view.tone]}>
        <span aria-hidden="true">{ICONS[view.tone]}</span> {view.text}
      </p>
      {view.href !== null && (
        <a href={view.href} target="_blank" rel="noopener noreferrer">
          View block on mempool.space
        </a>
      )}
      <LiveRegion message={view.text} />
    </div>
  );
}
