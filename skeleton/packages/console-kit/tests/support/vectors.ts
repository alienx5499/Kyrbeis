// Typed view of skeleton/vectors/vectors.json for Kit tests.
// Inclusion vectors carry no leaf hash; it comes from merkle.leaves[leaf_index].
import raw from "../../../../vectors/vectors.json" with { type: "json" };

export interface VectorLeaf {
  readonly input: string;
  readonly leaf_hash: string;
}

export interface VectorInclusion {
  readonly leaf_index: number;
  readonly tree_size: number;
  readonly path: readonly string[];
  readonly root: string;
}

interface VectorFile {
  readonly merkle: {
    readonly leaves: readonly VectorLeaf[];
    readonly inclusion_proofs: readonly VectorInclusion[];
  };
}

const file = raw as unknown as VectorFile;

export const leaves: readonly VectorLeaf[] = file.merkle.leaves;
export const inclusionProofs: readonly VectorInclusion[] = file.merkle.inclusion_proofs;

export function utf8(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

/** Wire-shaped inputs for one inclusion vector (mirrors api-types.ts). */
export interface InclusionCase {
  readonly revision: { seq: number; leaf_hash: string };
  readonly proof: { leaf_index: number; tree_size: number; leaf_hash: string; path: string[] };
  readonly digest: { id: string; tip_seq: number; tree_size: number; root: string };
}

export function inclusionCase(v: VectorInclusion): InclusionCase {
  const leaf = leaves[v.leaf_index];
  if (leaf === undefined) throw new Error(`no leaf for index ${v.leaf_index}`);
  return {
    revision: { seq: v.leaf_index, leaf_hash: leaf.leaf_hash },
    proof: {
      leaf_index: v.leaf_index,
      tree_size: v.tree_size,
      leaf_hash: leaf.leaf_hash,
      path: [...v.path],
    },
    digest: {
      id: `digest-${v.tree_size}`,
      tip_seq: v.tree_size - 1,
      tree_size: v.tree_size,
      root: v.root,
    },
  };
}
