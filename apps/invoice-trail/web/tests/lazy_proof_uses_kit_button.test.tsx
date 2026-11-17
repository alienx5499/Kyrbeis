// proves H15.7
import { readFileSync } from "node:fs";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { LazyProof } from "../src/components/LazyProof.js";
import { digestFor, invoiceHistory } from "./helpers.js";

const revision = invoiceHistory(3)[0] as ReturnType<typeof invoiceHistory>[number];
const digest = digestFor("dg-1", 3);

describe("lazy_proof_uses_kit_button", () => {
  it("renders the idle state with the Kit button classes", () => {
    const html = renderToStaticMarkup(<LazyProof revision={revision} digest={digest} />);
    expect(html).toMatch(/<button [^>]*class="kk-btn kk-btn-[a-z]+"[^>]*>Load proof<\/button>/);
  });

  it("imports Button from the Kit and writes no raw button element", () => {
    const source = readFileSync(
      new URL("../src/components/LazyProof.tsx", import.meta.url),
      "utf8",
    );
    expect(source).toMatch(/\bButton\b[^;]*from "@kyrbeis\/console-kit"/s);
    expect(source).not.toMatch(/<button\b/);
  });
});
