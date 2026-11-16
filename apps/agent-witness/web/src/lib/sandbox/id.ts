const ID_PATTERN = /^[A-Za-z0-9._-]{1,64}$/;

/** A sandbox ledger id from a URL segment: short, plain characters; otherwise null. */
export function parseSandboxId(raw: string | null): string | null {
  return raw !== null && ID_PATTERN.test(raw) && raw !== "." && raw !== ".." ? raw : null;
}
