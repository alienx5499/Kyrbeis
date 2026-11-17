// Inspection helpers for the seeded property tests: they read generated values
// and their transformations (see gen.ts) and change nothing.

/** Every string value and every object key in `value`, in `Object.keys` order. */
export function collectStrings(value: unknown): string[] {
  const out: string[] = [];
  const visit = (node: unknown): void => {
    if (typeof node === "string") {
      out.push(node);
    } else if (Array.isArray(node)) {
      (node as unknown[]).forEach(visit);
    } else if (typeof node === "object" && node !== null) {
      for (const key of Object.keys(node)) {
        out.push(key);
        visit((node as Record<string, unknown>)[key]);
      }
    }
  };
  visit(value);
  return out;
}

/**
 * How many strings and keys differ between two values of the same shape, such
 * as an input and `toNfd(input)`. Throws if the shapes differ.
 */
export function countChangedStrings(a: unknown, b: unknown): number {
  const left = collectStrings(a);
  const right = collectStrings(b);
  if (left.length !== right.length) {
    throw new RangeError(`shapes differ: ${left.length} strings against ${right.length}`);
  }
  let changed = 0;
  left.forEach((s, i) => {
    if (s !== right[i]) changed++;
  });
  return changed;
}

/**
 * The key order of every object in `value`, by path. A path is the JSON text
 * of a list: `.key` for an object key and `#index` for an array position. The
 * map does not depend on the order objects are visited in, so it can compare a
 * value with its shuffled copy.
 */
export function keyOrders(value: unknown): Map<string, string[]> {
  const out = new Map<string, string[]>();
  const visit = (node: unknown, path: readonly string[]): void => {
    if (Array.isArray(node)) {
      for (const [i, item] of (node as unknown[]).entries()) visit(item, [...path, `#${i}`]);
    } else if (typeof node === "object" && node !== null) {
      const keys = Object.keys(node);
      out.set(JSON.stringify(path), keys);
      for (const key of keys) {
        visit((node as Record<string, unknown>)[key], [...path, `.${key}`]);
      }
    }
  };
  visit(value, []);
  return out;
}
