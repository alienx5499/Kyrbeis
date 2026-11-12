// @vitest-environment jsdom
// Test for the action detail view (task 13.1; proves W9.4).
//
// Component interface this test defines (13.3 must implement it):
//   src/components/ActionDetailView.tsx
//     export function ActionDetailView({ detail }: { detail: ActionDetail }): JSX.Element
//   (ActionDetail from src/lib/detail.ts) rendering console-kit RevisionHistory (history),
//   ProofPath (revision, proof, digest) and AnchorBadge (anchor, expected digest).
//   Without a digest the proof and anchor show their console-kit empty states
//   ("No proof to check.", "No anchor yet."); the page never invents a digest.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ActionDetailView } from "../src/components/ActionDetailView.js";
import { detailWith, hex } from "./support/fixtures.js";

afterEach(cleanup);

describe("detail_shows_history_proof_anchor", () => {
  it("shows the revision history, the inclusion proof and the anchor", () => {
    render(<ActionDetailView detail={detailWith()} />);
    expect(screen.getByLabelText("Revision history")).toBeTruthy();
    expect(screen.getByText("Version 2")).toBeTruthy();
    expect(screen.getByText("Version 1")).toBeTruthy();
    expect(screen.getByLabelText("Inclusion proof")).toBeTruthy();
    expect(document.body.textContent).toContain(hex("d").slice(0, 8));
    expect(document.body.textContent).toContain("Anchor pending");
  });

  it("shows a confirmed anchor with its block height", () => {
    const base = detailWith();
    const detail = detailWith({
      anchor: {
        ...(base.anchor as NonNullable<typeof base.anchor>),
        state: "confirmed",
        bitcoin_height: 900000,
        bitcoin_block_hash: hex("a"),
        proof_hex: "00",
      },
    });
    render(<ActionDetailView detail={detail} />);
    expect(document.body.textContent).toContain("Confirmed at block 900000");
  });

  it("shows the empty proof and anchor states when no digest covers the revision", () => {
    const base = detailWith();
    render(
      <ActionDetailView detail={{ history: base.history, revision: base.revision }} />,
    );
    expect(screen.getByLabelText("Revision history")).toBeTruthy();
    expect(screen.queryByLabelText("Inclusion proof")).toBeNull();
    expect(document.body.textContent).toContain("No proof to check.");
    expect(document.body.textContent).toContain("No anchor yet.");
  });
});
