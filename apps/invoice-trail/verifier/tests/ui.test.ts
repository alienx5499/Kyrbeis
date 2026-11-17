// Requirement H2.5: the note says what an offline check can and cannot show about the newest version.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { honestNote } from "../src/ui.js";

const html = readFileSync(
  join(dirname(fileURLToPath(import.meta.url)), "..", "verify.html"),
  "utf8",
);

const confirmed = { state: "confirmed", bitcoin_block: 100 };

describe("honest_note_covers_newest_as_of_digest", () => {
  // proves H2.5
  for (const [name, anchor] of [
    ["confirmed", confirmed],
    ["unconfirmed", null],
  ] as const) {
    it(`states the newest-version limit when the anchor is ${name}`, () => {
      const note = honestNote(anchor);
      expect(note).toContain("newest version as of the Digest");
      expect(note).toContain("cannot prove");
      expect(note).toContain("no later revision");
      expect(note).toContain("online check in the CA view");
      expect(note).not.toContain("\u2014");
    });
  }

  // proves H2.5
  it("is present in the built verify.html", () => {
    expect(html).toContain("newest version as of the Digest");
    expect(html).toContain("online check in the CA view");
  });
});
