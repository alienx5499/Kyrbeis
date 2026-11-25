/** Manifest of the art files (D15.4, D15.5). Sizes are the real pixel sizes of the files. */
export interface ArtEntry {
  file: string;
  width: number;
  height: number;
  alt: string;
}

export const ART = {
  hero: {
    file: "hero.webp",
    width: 2560,
    height: 1442,
    alt: "A hand-drawn desk with a ledger, a magnifying glass and a wax seal",
  },
  "agent-witness": {
    file: "agent-witness.webp",
    width: 2560,
    height: 1442,
    alt: "A hand-drawn robot writing its actions into a ledger while a witness watches",
  },
  "invoice-trail": {
    file: "invoice-trail.webp",
    width: 2560,
    height: 1442,
    alt: "A hand-drawn stack of invoices with edit marks and a cancelled stamp",
  },
  problem: {
    file: "problem.webp",
    width: 2560,
    height: 1442,
    alt: "A hand-drawn record book with pages torn out and rewritten",
  },
  tamper: {
    file: "tamper.webp",
    width: 2560,
    height: 1442,
    alt: "A hand-drawn ledger row altered with red ink, with a broken seal beside it",
  },
  "how-it-works": {
    file: "how-it-works.webp",
    width: 2560,
    height: 854,
    alt: "A hand-drawn strip showing a record written, a digest made and a seal stamped",
  },
  "not-found": {
    file: "not-found.webp",
    width: 2560,
    height: 854,
    alt: "A hand-drawn empty shelf where a ledger should be",
  },
  architecture: {
    file: "architecture.webp",
    width: 2560,
    height: 1707,
    alt: "A hand-drawn diagram of the ledger, the anchors and the public mirror",
  },
  seal: { file: "seal.webp", width: 640, height: 640, alt: "A round wax seal stamped on a page" },
  "logo-mark-256": {
    file: "logo-mark-256.png",
    width: 256,
    height: 256,
    alt: "Kyrbeis logo mark",
  },
  "logo-mark-180": { file: "logo-mark-180.png", width: 180, height: 180, alt: "Kyrbeis logo mark" },
  "logo-mark-ink-256": {
    file: "logo-mark-ink-256.png",
    width: 256,
    height: 256,
    alt: "Kyrbeis logo mark",
  },
  "logo-mark-ink-180": {
    file: "logo-mark-ink-180.png",
    width: 180,
    height: 180,
    alt: "Kyrbeis logo mark",
  },
} as const satisfies Record<string, ArtEntry>;

export type ArtName = keyof typeof ART;
