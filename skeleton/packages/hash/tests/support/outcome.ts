// Helpers for tests that require a verifier to answer false and never throw (HTS-6.2).
import { expect } from "vitest";

export type Outcome = boolean | string;

/** The verifier's answer, or a description of how it threw or rejected. */
export async function outcome(run: () => Promise<boolean>): Promise<Outcome> {
  try {
    return await run();
  } catch (error) {
    return `threw or rejected: ${String(error)}`;
  }
}

/** Asserts the outcome is the boolean false (never a throw), with `where` in each message. */
export function expectFalse(result: Outcome, where: string): void {
  expect(typeof result, `boolean result, ${where}`).toBe("boolean");
  expect(result, `result, ${where}`).toBe(false);
}
