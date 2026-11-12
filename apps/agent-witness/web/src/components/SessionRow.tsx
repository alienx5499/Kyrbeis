import type { TimelineSession } from "../lib/timeline.js";
import { ActionRow } from "./ActionRow.js";

/** One agent session with its actions in order. */
export function SessionRow({ session }: { session: TimelineSession }) {
  return (
    <section
      className="card"
      data-testid="session-row"
      style={{ minWidth: 0, overflowWrap: "anywhere" }}
    >
      <h2>
        Session <span>{session.state}</span>
      </h2>
      <p className="muted">
        {session.startedAt}
        {session.stoppedAt === null ? "" : ` to ${session.stoppedAt}`}
      </p>
      <ul style={{ listStyle: "none", margin: 0, padding: 0, minWidth: 0 }}>
        {session.actions.map((a) => (
          <ActionRow key={a.id} action={a} />
        ))}
      </ul>
    </section>
  );
}
