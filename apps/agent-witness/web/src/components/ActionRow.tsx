import Link from "next/link";
import type { TimelineAction } from "../lib/timeline.js";

/** One agent action: tool, path (or "redacted"), time and status, linking to its detail page. */
export function ActionRow({ action }: { action: TimelineAction }) {
  return (
    <li
      data-testid="action-row"
      style={{ minWidth: 0, overflowWrap: "anywhere", padding: "4px 0" }}
    >
      <Link href={`/actions/${encodeURIComponent(action.id)}`}>
        <strong>{action.tool}</strong>
      </Link>{" "}
      <span>{action.path}</span>{" "}
      <time dateTime={action.at}>{action.at}</time>{" "}
      <span className="status">{action.status}</span>
    </li>
  );
}
