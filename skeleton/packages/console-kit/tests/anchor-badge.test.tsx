// @vitest-environment jsdom
// proves C5 (examples), C8.3 (live region), C8.1 (states)
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ApiError } from "../src/api.js";
import type { AnchorJson } from "../src/api-types.js";
import { AnchorBadge } from "../src/components/AnchorBadge.js";

afterEach(cleanup);

const HASH = "00000000000000000001a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7";

const base = {
  digest_id: "d1",
  ledger: "demo",
  root: "ab".repeat(32),
  version: 1,
  attempts: 0,
  requested_at: 1_700_000_000,
  submitted_at: null,
};

function confirmed(over: Record<string, unknown> = {}): AnchorJson {
  return {
    ...base,
    state: "confirmed",
    bitcoin_height: 850_123,
    bitcoin_block_hash: HASH,
    proof_hex: "00",
    ...over,
  } as AnchorJson;
}

function plain(state: "requested" | "pending" | "failed"): AnchorJson {
  return { ...base, state };
}

function region(container: HTMLElement): string {
  return container.querySelector("[aria-live]")?.textContent ?? "";
}

describe("anchor_badge_pending_then_confirmed (C5.2, C5.3, C5.5, C13.4)", () => {
  for (const state of ["requested", "pending", "failed"] as const) {
    it(`shows ${state} in words and never "Confirmed"`, () => {
      const { container } = render(<AnchorBadge anchor={plain(state)} />);
      expect(document.body.textContent?.toLowerCase()).toContain(state);
      expect(document.body.textContent).not.toMatch(/confirmed/i);
      expect(container.querySelector("a")).toBeNull();
    });
  }

  it("shows 'Confirmed at block N' linked to mempool.space for a valid confirmed anchor", () => {
    const { container } = render(<AnchorBadge anchor={confirmed()} />);
    expect(document.body.textContent).toContain("Confirmed at block 850123");
    const link = container.querySelector("a");
    expect(link?.getAttribute("href")).toBe(`https://mempool.space/block/${HASH}`);
  });

  it("accepts an uppercase 64-hex block hash and block height 0", () => {
    const upper = HASH.toUpperCase();
    const { container } = render(
      <AnchorBadge anchor={confirmed({ bitcoin_height: 0, bitcoin_block_hash: upper })} />,
    );
    expect(document.body.textContent).toContain("Confirmed at block 0");
    expect(container.querySelector("a")?.getAttribute("href")).toBe(
      `https://mempool.space/block/${upper}`,
    );
  });

  it("moves from pending to confirmed when the anchor prop changes", () => {
    const { rerender } = render(<AnchorBadge anchor={plain("pending")} />);
    expect(document.body.textContent).not.toMatch(/confirmed/i);
    rerender(<AnchorBadge anchor={confirmed()} />);
    expect(document.body.textContent).toContain("Confirmed at block 850123");
  });
});

describe("anchor_badge_never_confirmed_without_height (C5.4, C13.4)", () => {
  const cases: [string, Record<string, unknown>][] = [
    ["missing height", { bitcoin_height: undefined }],
    ["null height", { bitcoin_height: null }],
    ["non-integer height", { bitcoin_height: 12.5 }],
    ["string height", { bitcoin_height: "850123" }],
    ["NaN height", { bitcoin_height: Number.NaN }],
    ["missing hash", { bitcoin_block_hash: undefined }],
    ["short hash", { bitcoin_block_hash: HASH.slice(2) }],
    ["long hash", { bitcoin_block_hash: `${HASH}00` }],
    ["non-hex hash", { bitcoin_block_hash: "zz".repeat(32) }],
  ];

  for (const [name, over] of cases) {
    it(`shows a failed state, no "Confirmed" and no link for ${name}`, () => {
      const { container } = render(<AnchorBadge anchor={confirmed(over)} />);
      expect(document.body.textContent).not.toMatch(/confirmed/i);
      expect(document.body.textContent?.toLowerCase()).toContain("failed");
      expect(container.querySelector("a")).toBeNull();
    });
  }
});

describe("AnchorBadge seal and block number (D6.3)", () => {
  it("draws a CSS circle when no seal is given", () => {
    const { container } = render(<AnchorBadge anchor={confirmed()} />);
    expect(container.querySelector(".kk-seal .kk-seal-circle")).not.toBeNull();
  });

  it("renders the seal slot instead of the circle", () => {
    const { container } = render(
      <AnchorBadge anchor={confirmed()} seal={<img alt="Wax seal" src="/seal.webp" />} />,
    );
    expect(container.querySelector(".kk-seal img")?.getAttribute("alt")).toBe("Wax seal");
    expect(container.querySelector(".kk-seal-circle")).toBeNull();
  });

  it("shows the block number in mono under the seal when confirmed", () => {
    const { container } = render(<AnchorBadge anchor={confirmed()} />);
    expect(container.querySelector("code.kk-block")?.textContent).toBe("850123");
  });

  for (const state of ["requested", "pending"] as const) {
    it(`says "waiting for a seal" in blue for ${state}, with no block number`, () => {
      const { container } = render(<AnchorBadge anchor={plain(state)} />);
      expect(container.querySelector(".kk-mark-waiting")?.textContent).toBe("waiting for a seal");
      expect(container.querySelector("code.kk-block")).toBeNull();
    });
  }

  it("does not say waiting for a failed anchor", () => {
    render(<AnchorBadge anchor={plain("failed")} />);
    expect(document.body.textContent).not.toContain("waiting for a seal");
  });
});

describe("AnchorBadge announces the result (C8.3)", () => {
  it("puts a pending state in a live region", () => {
    const { container } = render(<AnchorBadge anchor={plain("pending")} />);
    expect(region(container).toLowerCase()).toContain("pending");
  });

  it("puts the confirmed result in a live region", () => {
    const { container } = render(<AnchorBadge anchor={confirmed()} />);
    expect(region(container)).toContain("Confirmed at block 850123");
  });

  it("puts a malformed confirmed result in a live region without 'Confirmed'", () => {
    const { container } = render(<AnchorBadge anchor={confirmed({ bitcoin_height: undefined })} />);
    expect(region(container).toLowerCase()).toContain("failed");
    expect(region(container)).not.toMatch(/confirmed/i);
  });
});

describe("AnchorBadge empty, loading and error states (C8.1)", () => {
  it("shows the empty view when there is no anchor", () => {
    const { container } = render(<AnchorBadge />);
    expect(container.querySelector('[role="status"]')).not.toBeNull();
    expect(container.querySelector("a")).toBeNull();
    expect(document.body.textContent).not.toMatch(/confirmed at/i);
  });

  it("shows the loading view when loading", () => {
    const { container } = render(<AnchorBadge loading />);
    expect(container.querySelector(".spinner")).not.toBeNull();
  });

  it("shows only the code and message of an error", () => {
    const { container } = render(
      <AnchorBadge anchor={confirmed()} error={new ApiError("not_found", "No such anchor.")} />,
    );
    const alert = container.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain("not_found");
    expect(alert?.textContent).toContain("No such anchor.");
    expect(document.body.textContent).not.toContain("Confirmed at block");
  });
});
