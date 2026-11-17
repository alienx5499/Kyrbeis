// Hostile, non-typed inputs to the verifiers (HTS-6.2, design: Property 6). Starting from a
// valid proof, each mutation breaks one thing the types promise (a hash, a size, the path,
// the proof itself); every result must be the boolean false and never a throw. The
// unmodified case must be true, so each false is caused by the mutation.

import { describe, expect, it } from "vitest";
import { expectFalse, outcome } from "./support/outcome.js";
import { int, mulberry32, pick } from "./support/prng.js";
import {
  bytesOfLength,
  CON,
  consistency,
  INC,
  inclusion,
  NOT_HASHES,
  NOT_NUMBERS,
  NOT_OBJECTS,
  NOT_SAFE_NUMBERS,
  replaceEntry,
} from "./support/proofs.js";

interface Args {
  first: unknown;
  second: unknown;
  proof: unknown;
}
interface Mutation {
  name: string;
  apply: (a: Args) => Args;
}

const HOSTILE_HASHES: readonly [string, unknown][] = [
  ...NOT_HASHES,
  ...NOT_OBJECTS,
  ["a plain array of 32 numbers", Array.from({ length: 32 }, () => 1)],
  ["a Uint16Array of 32", new Uint16Array(32)],
  ["31 bytes", bytesOfLength(31)],
  ["33 bytes", bytesOfLength(33)],
  ["0 bytes", new Uint8Array(0)],
];
const HOSTILE_SIZES: readonly [string, unknown][] = [
  ...NOT_SAFE_NUMBERS,
  ...NOT_NUMBERS,
  ["-1", -1],
];
const HOSTILE_PATHS: readonly [string, unknown][] = [
  ...NOT_OBJECTS,
  ["an object with length 3", { length: 3 }],
  ["a Set", new Set()],
  ["a Uint8Array", bytesOfLength(32)],
];

function withField(proof: unknown, key: string, value: unknown): unknown {
  return { ...(typeof proof === "object" && proof !== null ? proof : {}), [key]: value };
}

function withEntry(proof: unknown, last: boolean, value: unknown): unknown {
  const path = (proof as { path?: unknown } | null)?.path;
  if (!Array.isArray(path)) return proof;
  return withField(
    proof,
    "path",
    replaceEntry(path as Uint8Array[], last ? path.length - 1 : 0, value),
  );
}

function mutations(sizeKeys: readonly [string, string]): Mutation[] {
  const out: Mutation[] = [
    { name: "proof is an empty array", apply: (a) => ({ ...a, proof: [] }) },
    {
      name: "path getter throws",
      apply: (a) => ({
        ...a,
        proof: Object.defineProperty(withField(a.proof, "x", 0), "path", {
          enumerable: true,
          get() {
            throw new Error("hostile getter");
          },
        }),
      }),
    },
  ];
  for (const [n, v] of NOT_OBJECTS)
    out.push({ name: `proof is ${n}`, apply: (a) => ({ ...a, proof: v }) });
  for (const [n, v] of HOSTILE_PATHS)
    out.push({
      name: `path is ${n}`,
      apply: (a) => ({ ...a, proof: withField(a.proof, "path", v) }),
    });
  for (const [n, v] of HOSTILE_HASHES) {
    out.push({ name: `first hash is ${n}`, apply: (a) => ({ ...a, first: v }) });
    out.push({ name: `second hash is ${n}`, apply: (a) => ({ ...a, second: v }) });
    out.push({
      name: `first path entry is ${n}`,
      apply: (a) => ({ ...a, proof: withEntry(a.proof, false, v) }),
    });
    out.push({
      name: `last path entry is ${n}`,
      apply: (a) => ({ ...a, proof: withEntry(a.proof, true, v) }),
    });
  }
  for (const key of sizeKeys) {
    for (const [n, v] of HOSTILE_SIZES) {
      out.push({
        name: `${key} is ${n}`,
        apply: (a) => ({ ...a, proof: withField(a.proof, key, v) }),
      });
    }
  }
  return out;
}

const HOSTILE_SEED = 0x686f7331;
const HOSTILE_RANDOM_CASES = 128;

describe("hostile non-typed inputs resolve to false", () => {
  const cases: {
    name: string;
    run: (a: Args) => Promise<boolean>;
    valid: Args;
    list: Mutation[];
  }[] = [
    {
      name: "verifyInclusion",
      run: (a: Args) => inclusion(a.first, a.proof, a.second),
      valid: { first: INC.leaf, second: INC.root, proof: INC.proof },
      list: mutations(["leaf_index", "tree_size"]),
    },
    {
      name: "verifyConsistency",
      run: (a: Args) => consistency(a.first, a.second, a.proof),
      valid: { first: CON.oldRoot, second: CON.newRoot, proof: CON.proof },
      list: mutations(["old_size", "new_size"]),
    },
  ];

  for (const { name, run, valid, list } of cases) {
    // proves HTS-6
    it(`${name}: the unmodified case is valid, so each false below comes from the mutation`, async () => {
      expect(await run(valid)).toBe(true);
    });

    // proves HTS-6
    it(`${name}: each single hostile mutation (${list.length}) resolves to false`, async () => {
      for (const m of list) {
        expectFalse(await outcome(() => run(m.apply(valid))), `${name}: ${m.name}`);
      }
    });

    // proves HTS-6
    it(`${name}: ${HOSTILE_RANDOM_CASES} random stacks of 2 to 3 mutations resolve to false`, async () => {
      const rng = mulberry32(HOSTILE_SEED);
      for (let i = 0; i < HOSTILE_RANDOM_CASES; i++) {
        const picked = Array.from({ length: int(rng, 2, 3) }, () => pick(rng, list));
        const args = picked.reduce<Args>((a, m) => m.apply(a), valid);
        const where = `${name}: seed=${HOSTILE_SEED} case=${i} mutations=[${picked.map((m) => m.name).join("; ")}]`;
        expectFalse(await outcome(() => run(args)), where);
      }
    });
  }
});
