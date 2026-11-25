// proves H13.3, H13.4, H13.5
import { readFileSync } from "node:fs";
import { ZONE_PATHS } from "@kyrbeis/console-kit";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import config from "../next.config.js";
import RootLayout, { metadata } from "../src/app/layout.js";
import { HomeView } from "../src/components/home/HomeView.js";
import { BASE_PATH } from "../src/lib/basePath.js";
import type { HomeData } from "../src/lib/home.js";
import { getSandbox, postSandbox } from "../src/lib/sandbox/client.js";
import { fetchAction, fetchActions, fetchSessions } from "../src/lib/webFetch.js";
import { detailWith } from "./support/fixtures.js";

afterEach(() => vi.unstubAllGlobals());

/** Same-site paths of the other app and the Site root, allowed in the header (H13.5). */
const SITE_PATHS = ["/", "/witness", "/invoices"];

const data: HomeData = {
  stats: { sessions: 1, actions: 1, capped: false, lastBlock: null },
  chips: [
    {
      id: "s1",
      startedAt: "2026-01-01T10:00:00Z",
      stoppedAt: null,
      mark: "waiting",
      actionCount: 1,
    },
  ],
  olderIds: [],
  selected: {
    sessionId: "s1",
    actions: [
      {
        id: "a1",
        tool: "write",
        path: "src/a.rs",
        pathKind: "path",
        at: "2026-01-01T10:00:00Z",
        status: "ok",
      },
    ],
    nextOffset: null,
  },
  detail: detailWith(),
};

/** Every href, src and srcset URL in the markup. */
function urls(html: string): string[] {
  const out: string[] = [];
  for (const m of html.matchAll(/\s(href|src|srcSet|srcset)="([^"]*)"/g)) {
    const value = (m[2] ?? "").replaceAll("&amp;", "&");
    if (m[1]?.toLowerCase() === "srcset") {
      for (const part of value.split(",")) out.push(part.trim().split(/\s+/)[0] ?? "");
    } else {
      out.push(value);
    }
  }
  return out.filter((u) => u !== "");
}

/** Next adds the base path to `/_next/*` itself; the picture's own `url` parameter is ours. */
function ourPath(url: string): string {
  if (url.startsWith("/_next/image?")) {
    return new URL(url, "http://x").searchParams.get("url") ?? "";
  }
  return url;
}

function inside(url: string): boolean {
  if (url.startsWith("#") || /^https?:\/\//.test(url)) return true;
  if (SITE_PATHS.includes(url.split(/[?#]/)[0] ?? "")) return true;
  return url === BASE_PATH || url.startsWith(`${BASE_PATH}/`) || url.startsWith(`${BASE_PATH}#`);
}

describe("every_href_stays_inside_base_path", () => {
  const layout = renderToStaticMarkup(
    <RootLayout>
      <HomeView data={data} />
    </RootLayout>,
  );
  const all = urls(layout).map(ourPath);

  it("finds links and pictures to check", () => {
    expect(all.length).toBeGreaterThan(8);
    expect(all.some((u) => u.includes("/art/"))).toBe(true);
    expect(all.some((u) => u.includes("/api/action"))).toBe(true);
  });

  it("starts every same-site path with the Base_Path or a header path", () => {
    expect(all.filter((u) => !inside(u))).toEqual([]);
  });

  it("starts every favicon url with the Base_Path", () => {
    const icons = metadata.icons as { url: string }[];
    expect(icons.length).toBe(2);
    for (const icon of icons) expect(icon.url.startsWith(`${BASE_PATH}/art/`)).toBe(true);
  });

  it("is a Zone at /witness", () => {
    expect(BASE_PATH).toBe("/witness");
  });
});

describe("base_path_matches_next_config", () => {
  it("takes the zone path from the shared zone list", () => {
    expect(BASE_PATH).toBe(ZONE_PATHS.witness);
  });

  it("gives next.config.ts the same basePath", () => {
    expect(config.basePath).toBe(BASE_PATH);
  });

  it("writes the path literal in neither basePath.ts nor next.config.ts", () => {
    for (const file of [
      new URL("../next.config.ts", import.meta.url),
      new URL("../src/lib/basePath.ts", import.meta.url),
    ]) {
      expect(readFileSync(file, "utf8")).not.toContain('"/witness"');
    }
  });
});

describe("fetch_callers_send_prefixed_path", () => {
  function stub() {
    const seen: string[] = [];
    vi.stubGlobal("fetch", async (input: unknown) => {
      seen.push(String(input));
      return new Response(JSON.stringify({ id: "x" }), { status: 200 });
    });
    return seen;
  }

  it("webFetch.ts prefixes every call", async () => {
    const seen = stub();
    await fetchActions("s1", 0);
    await fetchSessions(10);
    await fetchAction("a1");
    expect(seen).toHaveLength(3);
    for (const url of seen) expect(url.startsWith(`${BASE_PATH}/api/`)).toBe(true);
  });

  it("sandbox/client.ts prefixes both calls", async () => {
    const seen = stub();
    await postSandbox();
    await getSandbox("x").catch(() => undefined);
    expect(seen).toEqual([`${BASE_PATH}/api/sandbox`, `${BASE_PATH}/api/sandbox/x`]);
  });
});
