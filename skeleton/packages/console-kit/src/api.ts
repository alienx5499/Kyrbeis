import type {
  AnchorJson,
  ConsistencyJson,
  DigestJson,
  HeadJson,
  InclusionJson,
  ReportJson,
  RevisionJson,
} from "./api-types.js";

export class ApiError {
  constructor(
    readonly code: string,
    readonly message: string,
  ) {}
}

export const FIXED_ERROR = new ApiError("network", "Could not reach the ledger.");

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
  if (typeof body === "object" && body !== null && !Array.isArray(body)) {
    const { error, message } = body as Record<string, unknown>;
    if (typeof error === "string" && typeof message === "string") {
      return new ApiError(error, message);
    }
  }
  return FIXED_ERROR;
}

export function createApiClient(
  baseUrl: string,
  fetchImpl: typeof fetch = globalThis.fetch,
): ApiClient {
  async function get<T>(path: string): Promise<T> {
    let res: Response;
    let body: unknown;
    try {
      res = await fetchImpl(baseUrl + path, { method: "GET" });
      body = JSON.parse(await res.text());
    } catch {
      throw FIXED_ERROR;
    }
    if (!res.ok) throw errorFrom(body);
    return body as T;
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
