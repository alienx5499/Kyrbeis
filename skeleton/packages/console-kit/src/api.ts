import type {
  AnchorJson,
  ConsistencyJson,
  DigestJson,
  HeadJson,
  InclusionJson,
  ReportJson,
  RevisionJson,
} from "./api-types.js";
import { backoffMs } from "./lib/backoff.js";
import { isRecord } from "./lib/isRecord.js";

export class ApiError {
  constructor(
    readonly code: string,
    readonly message: string,
  ) {}
}

export const FIXED_ERROR = new ApiError(
  "network",
  "The night crew can't reach the ledger right now. Try again in a minute.",
);

export interface ApiClient {
  document(l: string, table: string, id: string): Promise<RevisionJson>;
  history(l: string, table: string, id: string): Promise<RevisionJson[]>;
  head(l: string, table: string, id: string, digestId: string): Promise<HeadJson>;
  digests(l: string): Promise<DigestJson[]>;
  inclusionProof(l: string, seq: number, digestId: string): Promise<InclusionJson>;
  consistencyProof(l: string, from: string, to: string): Promise<ConsistencyJson>;
  anchor(l: string, digestId: string): Promise<AnchorJson>;
  verify(l: string): Promise<ReportJson>;
  health(): Promise<{ status: string }>;
}

const enc = encodeURIComponent;

function errorFrom(body: unknown): ApiError {
  if (isRecord(body)) {
    const { error, message } = body;
    if (typeof error === "string" && typeof message === "string") {
      return new ApiError(error, message);
    }
  }
  return FIXED_ERROR;
}

export interface RetryOptions {
  readonly attempts?: number;
  readonly timeoutMs?: number;
  readonly sleep?: (ms: number) => Promise<void>;
  readonly random?: () => number;
}

type Attempt =
  | { readonly ok: true; readonly body: unknown }
  | {
      readonly ok: false;
      readonly error: ApiError;
      readonly transient: boolean;
      readonly retryAfter: string | null;
    };

const TRANSIENT_STATUS = new Set([429, 502, 503, 504]);
const RETRY_AFTER_STATUS = new Set([429, 503]);
const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

export function createApiClient(
  baseUrl: string,
  fetchImpl: typeof fetch = globalThis.fetch,
  { attempts = 3, timeoutMs = 8000, sleep = wait, random = Math.random }: RetryOptions = {},
): ApiClient {
  async function attempt(path: string): Promise<Attempt> {
    let res: Response;
    let text: string;
    try {
      res = await fetchImpl(baseUrl + path, {
        method: "GET",
        signal: AbortSignal.timeout(timeoutMs),
      });
      text = await res.text();
    } catch {
      return { ok: false, error: FIXED_ERROR, transient: true, retryAfter: null };
    }
    const transient = TRANSIENT_STATUS.has(res.status);
    const retryAfter = RETRY_AFTER_STATUS.has(res.status) ? res.headers.get("retry-after") : null;
    let body: unknown;
    try {
      body = JSON.parse(text);
    } catch {
      return { ok: false, error: FIXED_ERROR, transient, retryAfter };
    }
    if (!res.ok) return { ok: false, error: errorFrom(body), transient, retryAfter };
    return { ok: true, body };
  }

  async function get<T>(path: string): Promise<T> {
    for (let n = 1; ; n++) {
      const result = await attempt(path);
      if (result.ok) return result.body as T;
      if (!result.transient || n >= attempts) throw result.error;
      await sleep(backoffMs(n, result.retryAfter, random));
    }
  }

  const doc = (l: string, t: string, id: string) =>
    `/ledgers/${enc(l)}/documents/${enc(t)}/${enc(id)}`;

  return {
    document: (l, t, id) => get(doc(l, t, id)),
    history: (l, t, id) => get(`${doc(l, t, id)}/history`),
    head: (l, t, id, digestId) => get(`${doc(l, t, id)}/head?digest=${enc(digestId)}`),
    digests: (l) => get(`/ledgers/${enc(l)}/digests`),
    inclusionProof: (l, seq, digestId) =>
      get(`/ledgers/${enc(l)}/proofs/inclusion?seq=${enc(String(seq))}&digest=${enc(digestId)}`),
    consistencyProof: (l, from, to) =>
      get(`/ledgers/${enc(l)}/proofs/consistency?from=${enc(from)}&to=${enc(to)}`),
    anchor: (l, digestId) => get(`/ledgers/${enc(l)}/anchors/${enc(digestId)}`),
    verify: (l) => get(`/ledgers/${enc(l)}/verify`),
    health: () => get("/health"),
  };
}
