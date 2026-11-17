/** Top-level keys whose values differ between two revision data objects, sorted. */
export function changedFields(a: Record<string, unknown>, b: Record<string, unknown>): string[] {
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  return [...keys]
    .filter((k) => JSON.stringify(a[k] ?? null) !== JSON.stringify(b[k] ?? null))
    .sort();
}

export interface FieldChange {
  field: string;
  /** Absent when the field did not exist in the previous revision. */
  before: unknown;
  after: unknown;
  hadBefore: boolean;
}

/** Changed fields with their old and new values, in the order of `changedFields`. */
export function fieldChanges(
  a: Record<string, unknown>,
  b: Record<string, unknown>,
): FieldChange[] {
  return changedFields(a, b).map((field) => ({
    field,
    before: a[field],
    after: b[field],
    hadBefore: field in a && a[field] !== null && a[field] !== undefined,
  }));
}
