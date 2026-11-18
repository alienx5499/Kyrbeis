// proves H15.6
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ActionDetailView } from "../src/components/ActionDetailView.js";
import { ActionList } from "../src/components/home/ActionList.js";
import { SessionChips } from "../src/components/home/SessionChips.js";
import { detailWith } from "./support/fixtures.js";

const ISO = /\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/** Every `<time>` element in the markup as its dateTime value and its visible text. */
function times(html: string): Array<{ dateTime: string; text: string }> {
  return [...html.matchAll(/<time\b[^>]*\bdatetime="([^"]*)"[^>]*>(.*?)<\/time>/gis)].map((m) => ({
    dateTime: m[1] ?? "",
    text: (m[2] ?? "").replace(/<[^>]*>/g, ""),
  }));
}

/** True when each time keeps the ISO value in dateTime and shows something else to read. */
function allReadable(html: string): boolean {
  const found = times(html);
  return (
    found.length > 0 && found.every((t) => ISO.test(t.dateTime) && !ISO.test(t.text) && t.text)
  );
}

const action = {
  id: "a1",
  tool: "write",
  path: "src/a.rs",
  pathKind: "path" as const,
  at: "2026-01-01T10:00:00Z",
  status: "ok",
};

describe("iso_shown_as_readable_time_element", () => {
  it("action list shows a readable time with the ISO value in dateTime", () => {
    const html = renderToStaticMarkup(
      <ActionList
        sessionId="s1"
        actions={[action]}
        selectedActionId="a1"
        hasMore={false}
        onSelect={() => {}}
        onMore={() => {}}
      />,
    );
    expect(allReadable(html)).toBe(true);
    expect(times(html)[0]?.dateTime).toBe("2026-01-01T10:00:00Z");
    expect(times(html)[0]?.text).toContain("2026");
  });

  it("session chips show a readable time", () => {
    const html = renderToStaticMarkup(
      <SessionChips
        chips={[
          {
            id: "s1",
            startedAt: "2026-01-02T10:00:00Z",
            stoppedAt: null,
            mark: "sealed",
            actionIds: ["a1"],
          },
        ]}
        selectedId="s1"
        hasOlder={false}
        onSelect={() => {}}
        onOlder={() => {}}
      />,
    );
    // The chip is a text label, not a <time>; it must never show the raw ISO value.
    expect(html).toContain("2 Jan 10:00");
    expect(ISO.test(html.replace(/<[^>]*>/g, ""))).toBe(false);
  });

  it("action detail shows readable revision times", () => {
    const html = renderToStaticMarkup(<ActionDetailView detail={detailWith()} />);
    expect(allReadable(html)).toBe(true);
  });

  it("negative: raw ISO text inside a time element is not readable", () => {
    const raw = '<time datetime="2026-01-01T10:00:00Z">2026-01-01T10:00:00Z</time>';
    expect(allReadable(raw)).toBe(false);
    expect(allReadable("<p>no time</p>")).toBe(false);
  });
});
