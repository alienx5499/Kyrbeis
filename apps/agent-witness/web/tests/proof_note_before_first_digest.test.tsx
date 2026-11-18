// @vitest-environment jsdom
// proves N7
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ProofSection } from "../src/components/home/ProofSection.js";
import type { ActionDetail } from "../src/lib/detail.js";
import { detailWith } from "./support/fixtures.js";

afterEach(cleanup);

const NOTE = "The first seal is on its way; digests are made every few minutes.";

describe("proof_note_before_first_digest", () => {
  it("shows only the note, and no proof or anchor card, while no digest exists", () => {
    const noDigest = {
      ...detailWith(),
      digest: undefined,
      proof: undefined,
      anchor: undefined,
    } as unknown as ActionDetail;
    const { container } = render(<ProofSection detail={noDigest} number={3} />);
    expect(container.textContent).toContain(NOTE);
    expect(container.querySelector(".kk-proof")).toBeNull();
    expect(container.querySelector(".kk-anchor")).toBeNull();
  });

  it("renders both cards in the shared grid once a digest exists", () => {
    const { container } = render(<ProofSection detail={detailWith()} number={3} />);
    expect(container.textContent).not.toContain(NOTE);
    const grid = container.querySelector(".kk-split");
    expect(grid).not.toBeNull();
    expect(grid?.querySelector(".kk-proof")).not.toBeNull();
    expect(grid?.querySelector(".kk-anchor")).not.toBeNull();
  });
});
