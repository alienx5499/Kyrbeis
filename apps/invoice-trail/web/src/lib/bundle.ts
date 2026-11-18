import type { AnchorJson, DigestJson, InclusionJson, RevisionJson } from "@kyrbeis/console-kit";

export interface BundleRevision {
  seq: number;
  version: number;
  leaf_hash: string;
  canonical: Record<string, unknown>;
  inclusion: { leaf_index: number; tree_size: number; path: string[] } | null;
}

export type BundleAnchor =
  | { state: string; bitcoin_height?: number; bitcoin_block_hash?: string; proof_hex?: string }
  | "not yet anchored";

export interface Bundle {
  format: "invoice-trail-bundle";
  version: 1;
  document_id: string;
  /** Claim: version and seq of the newest revision in the list (H2.1). */
  newest_version: number;
  newest_seq: number;
  number: string;
  current: Record<string, unknown>;
  revisions: BundleRevision[];
  digest: {
    id: string;
    tip_seq: number;
    tree_size: number;
    root: string;
  } | null;
  anchor: BundleAnchor;
}

export interface BundleInput {
  documentId: string;
  history: RevisionJson[];
  /** One entry per history revision, in order; null where no proof exists. */
  inclusions: Array<InclusionJson | null>;
  digest: DigestJson | null;
  anchor: AnchorJson | null;
}

function toAnchor(anchor: AnchorJson | null): BundleAnchor {
  if (anchor === null) return "not yet anchored";
  if (anchor.state === "confirmed") {
    return {
      state: anchor.state,
      bitcoin_height: anchor.bitcoin_height,
      bitcoin_block_hash: anchor.bitcoin_block_hash,
      proof_hex: anchor.proof_hex,
    };
  }
  return { state: anchor.state };
}

/** Builds the bundle file; same shape as the Rust Bundle. */
export function assembleBundle(input: BundleInput): Bundle {
  const { history, inclusions } = input;
  const newest = history[history.length - 1];
  if (newest === undefined) throw new Error("empty history");
  if (inclusions.length !== history.length) throw new Error("inclusions do not match history");
  const revisions = history.map((rev, i): BundleRevision => {
    if (rev.canonical === null) throw new Error("revision is not JSON");
    const inc = inclusions[i] ?? null;
    return {
      seq: rev.seq,
      version: rev.version,
      leaf_hash: rev.leaf_hash,
      canonical: rev.canonical,
      inclusion:
        inc === null
          ? null
          : { leaf_index: inc.leaf_index, tree_size: inc.tree_size, path: [...inc.path] },
    };
  });
  const data = (newest.canonical as Record<string, unknown>).data;
  if (typeof data !== "object" || data === null) throw new Error("malformed revision data");
  const current = data as Record<string, unknown>;
  const number = current.number;
  if (typeof number !== "string") throw new Error("malformed revision data: number");
  const d = input.digest;
  return {
    format: "invoice-trail-bundle",
    version: 1,
    document_id: input.documentId,
    newest_version: newest.version,
    newest_seq: newest.seq,
    number,
    current,
    revisions,
    digest:
      d === null
        ? null
        : {
            id: d.id,
            tip_seq: d.tip_seq,
            tree_size: d.tree_size,
            root: d.root,
          },
    anchor: toAnchor(input.anchor),
  };
}

/** The file text: two-space indent and a final newline, as the Rust export writes it. */
export function bundleText(bundle: Bundle): string {
  return `${JSON.stringify(bundle, null, 2)}\n`;
}
