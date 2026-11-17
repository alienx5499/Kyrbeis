// @vitest-environment jsdom
// proves H15.8, H15.10
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { AnchorJson } from "../src/api-types.js";
import { AnchorBadge } from "../src/components/AnchorBadge.js";
import { styles } from "../src/styles.js";
import { must } from "./must.js";
import { ruleBody } from "./support/css.js";

afterEach(cleanup);

const base = {
  digest_id: "d1",
  ledger: "demo",
  root: "ab".repeat(32),
  version: 1,
  attempts: 0,
  requested_at: 1_700_000_000,
  submitted_at: null,
};

function pending(): AnchorJson {
  return { ...base, state: "pending" } as AnchorJson;
}

function confirmed(): AnchorJson {
  return {
    ...base,
    state: "confirmed",
    bitcoin_height: 850_123,
    bitcoin_block_hash: "00".repeat(8) + "ab".repeat(24),
    proof_hex: "00",
  } as AnchorJson;
}

/** Rule bodies, in stylesheet order, for every class the circle carries. */
function circleRules(el: Element): string[] {
  return Array.from(el.classList)
    .filter((c) => c.startsWith("kk-seal"))
    .map((c) => ruleBody(styles, `.${c}`));
}

describe("pending_seal_fallback_not_red (H15.8)", () => {
  it("draws the pending fallback circle without red", () => {
    const { container } = render(<AnchorBadge anchor={pending()} />);
    const circle = must(container.querySelector(".kk-seal-circle"), "fallback circle");
    const rules = circleRules(circle);
    expect(rules.length).toBeGreaterThanOrEqual(2);
    for (const body of rules) {
      expect(body).not.toMatch(/--color-red|--color-warning|#[0-9a-f]{3,8}|\bred\b/i);
    }
  });

  it("marks the pending circle with its own class and keeps it distinct from a confirmed one", () => {
    const wait = render(<AnchorBadge anchor={pending()} />).container;
    const waitClasses = must(wait.querySelector(".kk-seal-circle")).className;
    cleanup();
    const done = render(<AnchorBadge anchor={confirmed()} />).container;
    const doneClasses = must(done.querySelector(".kk-seal-circle")).className;
    expect(waitClasses).not.toBe(doneClasses);
  });

  it("reads the rule inside its own braces: red elsewhere in the stylesheet does not matter", () => {
    const { container } = render(<AnchorBadge anchor={pending()} />);
    const circle = must(container.querySelector(".kk-seal-circle"));
    const cls = Array.from(circle.classList).find((c) => c !== "kk-seal-circle");
    expect(cls, "a pending modifier class").toBeDefined();
    const mutated = `${styles}\n.kk-unrelated{color:red;background:var(--color-red)}`;
    expect(ruleBody(mutated, `.${cls}`)).toBe(ruleBody(styles, `.${cls}`));
  });
});
