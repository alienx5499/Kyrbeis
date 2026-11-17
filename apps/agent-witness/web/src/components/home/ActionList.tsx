import { Button, Card, Timestamp } from "@kyrbeis/console-kit";
import type { ActionRow } from "../../lib/actions.js";
import { withBase } from "../../lib/basePath.js";
import { type PathTone, pathLabel } from "../../lib/pathLabel.js";

export interface ActionListProps {
  sessionId: string;
  actions: ActionRow[];
  selectedActionId: string | null;
  hasMore: boolean;
  onSelect: (id: string) => void;
  onMore: () => void;
}

const TONE: Record<PathTone, string> = {
  default: "",
  "ink-soft": " kk-tone-soft",
  blue: " kk-tone-blue",
};

/** The selected session's actions, one row each (D8.5), with the download link and the quiet link (D8.6). */
export function ActionList({
  actions,
  selectedActionId,
  hasMore,
  onSelect,
  onMore,
}: ActionListProps) {
  return (
    <Card>
      <ol className="kk-actions" aria-label="Actions">
        {actions.map((a, i) => {
          const label = pathLabel(a.pathKind, a.path);
          const selected = a.id === selectedActionId;
          return (
            <li
              key={a.id}
              className={selected ? "kk-action-row kk-action-selected" : "kk-action-row"}
            >
              <button
                type="button"
                className="kk-action-btn"
                aria-current={selected}
                onClick={() => onSelect(a.id)}
              >
                <span className="kk-seq">{i + 1}</span>
                <strong>{a.tool}</strong>
                <Timestamp className="mono" iso={a.at} />
                <span className={`mono kk-action-path${TONE[label.tone]}`}>{label.text}</span>
              </button>
            </li>
          );
        })}
      </ol>
      {hasMore ? (
        <Button variant="secondary" onClick={onMore}>
          show more
        </Button>
      ) : null}
      <div className="kk-action-tools">
        {selectedActionId === null ? null : (
          <Button
            variant="primary"
            href={withBase(`/api/action?id=${encodeURIComponent(selectedActionId)}`)}
            download="action-proof.json"
          >
            {"Download this action's proof (JSON)"}
          </Button>
        )}
        <Button variant="quiet" href="#record">
          All of this session&apos;s actions
        </Button>
      </div>
    </Card>
  );
}
