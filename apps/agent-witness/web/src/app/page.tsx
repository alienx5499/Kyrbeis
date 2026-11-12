import { ApiError } from "@kyrbeis/console-kit";
import { Timeline, type TimelineResult } from "../components/Timeline.js";
import { createClient } from "../lib/client.js";
import { readConfig } from "../lib/config.js";
import { loadTimeline } from "../lib/timeline.js";

export const dynamic = "force-dynamic";

async function load(): Promise<TimelineResult> {
  const config = readConfig(process.env);
  try {
    const timeline = await loadTimeline(createClient(config.apiUrl, fetch), config.ledgerId);
    return timeline.sessions.length === 0 ? { kind: "empty" } : { kind: "filled", timeline };
  } catch (e) {
    if (e instanceof ApiError) return { kind: "error", error: e };
    throw e;
  }
}

export default async function Page() {
  return <Timeline result={await load()} />;
}
