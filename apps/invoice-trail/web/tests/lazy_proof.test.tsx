// @vitest-environment jsdom
// Component tests for older-revision proofs (task 15.1; proves I9.4, I14.3).
//
// Component API these tests assume (task 15.3 must implement it):
//   src/components/LazyProof.tsx   ("use client")
//     export function LazyProof(props: { revision: RevisionJson; digest: DigestJson }): JSX.Element
//   Renders a button named "Load proof". On click it calls the global fetch ONCE with
//   `/api/proof?seq=<revision.seq>&digest=<digest.id>` and method GET (no body, no
//   Authorization header), shows console-kit ProofPath loading, then ProofPath
//   (aria-label "Inclusion proof") with the returned InclusionJson. A non-2xx answer with
//   body { error, message } shows console-kit ErrorView (role="alert" with the code).
//   Nothing is requested before the click.
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { LazyProof } from "../src/components/LazyProof.js";
import { digestFor, hexOf, inclusionFor, invoiceHistory } from "./helpers.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

let calls: Array<{ url: string; init?: RequestInit }>;
function stubFetch(status: number, body: unknown) {
  calls = [];
  vi.stubGlobal("fetch", async (input: unknown, init?: RequestInit) => {
    calls.push({ url: String(input), init });
    return new Response(JSON.stringify(body), { status });
  });
}
beforeEach(() => {
  calls = [];
});

const revision = invoiceHistory(3)[0] as ReturnType<typeof invoiceHistory>[number];
const digest = digestFor("dg-1", 3);

describe("lazy_proof_loads_on_click", () => {
  it("requests nothing until the button is clicked", () => {
    stubFetch(200, inclusionFor(1));
    render(<LazyProof revision={revision} digest={digest} />);
    expect(screen.getByRole("button", { name: /load proof/i })).toBeTruthy();
    expect(calls).toHaveLength(0);
  });

  it("calls the app's own GET /api/proof once and shows the proof path", async () => {
    stubFetch(200, inclusionFor(1));
    render(<LazyProof revision={revision} digest={digest} />);
    fireEvent.click(screen.getByRole("button", { name: /load proof/i }));
    await waitFor(() => expect(screen.getByLabelText("Inclusion proof")).toBeTruthy());
    expect(calls).toHaveLength(1);
    expect(calls[0]?.url).toBe("/invoices/api/proof?seq=1&digest=dg-1");
    expect(calls[0]?.init?.method ?? "GET").toBe("GET");
    expect(calls[0]?.init?.body).toBeUndefined();
    expect(new Headers(calls[0]?.init?.headers).has("authorization")).toBe(false);
    expect(document.body.textContent).toContain(hexOf("1").slice(0, 8));
  });

  it("shows the error view when the proof request fails", async () => {
    stubFetch(404, { error: "unknown_digest", message: "no such digest" });
    render(<LazyProof revision={revision} digest={digest} />);
    fireEvent.click(screen.getByRole("button", { name: /load proof/i }));
    await waitFor(() => expect(screen.getByRole("alert")).toBeTruthy());
    expect(screen.getByRole("alert").textContent).toContain("unknown_digest");
    expect(screen.queryByLabelText("Inclusion proof")).toBeNull();
  });
});
