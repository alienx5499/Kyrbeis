export interface FakeReply {
  readonly status?: number;
  /** JSON-encoded as the body unless `raw` is set. */
  readonly body?: unknown;
  readonly raw?: string;
  /** Reject instead of replying, as a network failure does. */
  readonly reject?: boolean;
}

export interface FakeCall {
  readonly url: string;
  readonly init: RequestInit | undefined;
}

export type FakeRoutes = Readonly<Record<string, FakeReply>>;

/** Replies from a map keyed by full URL; unknown URLs reply 404 with no body. */
export function fakeFetch(routes: FakeRoutes): { fetch: typeof fetch; calls: FakeCall[] } {
  const calls: FakeCall[] = [];
  const impl = async (input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
    const url = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
    calls.push({ url, init });
    const reply = routes[url];
    if (reply?.reject === true) throw new TypeError("network down");
    const text = reply?.raw ?? (reply?.body === undefined ? "" : JSON.stringify(reply.body));
    return new Response(text, { status: reply?.status ?? (reply === undefined ? 404 : 200) });
  };
  return { fetch: impl as typeof fetch, calls };
}
