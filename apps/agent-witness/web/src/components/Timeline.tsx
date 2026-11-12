import type { ApiError } from "@kyrbeis/console-kit";
import type { Timeline as TimelineData } from "../lib/timeline.js";
import { SessionRow } from "./SessionRow.js";
import { EmptyView, ErrorView, LoadingView } from "./States.js";

export type TimelineResult =
  | { kind: "loading" }
  | { kind: "empty" }
  | { kind: "error"; error: ApiError }
  | { kind: "filled"; timeline: TimelineData };

export function Timeline({ result }: { result: TimelineResult }) {
  switch (result.kind) {
    case "loading":
      return <LoadingView label="Loading agent sessions" />;
    case "empty":
      return <EmptyView message="No agent sessions have been recorded yet." />;
    case "error":
      return <ErrorView error={result.error} />;
    case "filled":
      return (
        <div style={{ minWidth: 0 }}>
          {result.timeline.sessions.map((s) => (
            <SessionRow key={s.id} session={s} />
          ))}
        </div>
      );
  }
}
