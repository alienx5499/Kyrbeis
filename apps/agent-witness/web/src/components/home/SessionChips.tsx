import { Button, Chip, Legend, Mark } from "@kyrbeis/console-kit";
import type { SessionChip } from "../../lib/sessions.js";

export interface SessionChipsProps {
  chips: SessionChip[];
  selectedId: string;
  hasOlder: boolean;
  onSelect: (id: string) => void;
  onOlder: () => void;
}

/** The Legend (shown once) and one chip per session, newest first (D8.4, D9.2). */
export function SessionChips({
  chips,
  selectedId,
  hasOlder,
  onSelect,
  onOlder,
}: SessionChipsProps) {
  return (
    <div className="kk-chips">
      <Legend marks={["sealed", "waiting"]} />
      <div className="kk-chip-row">
        {chips.map((c) => (
          <Chip key={c.id} pressed={c.id === selectedId} onClick={() => onSelect(c.id)}>
            <Mark kind={c.mark}>
              <time className="mono" dateTime={c.startedAt}>
                {c.startedAt}
              </time>
            </Mark>
          </Chip>
        ))}
        {hasOlder ? (
          <Button variant="secondary" onClick={onOlder}>
            show older
          </Button>
        ) : null}
      </div>
    </div>
  );
}
