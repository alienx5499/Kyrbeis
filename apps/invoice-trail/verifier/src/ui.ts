// Page script of the offline verifier (I11.1, I11.5). Reads a chosen file, runs verifyBundle and
// shows the result. It touches no network: the file is read through the File API only.

import type { BundleResult } from "./check.js";
import { verifyBundle } from "./check.js";

function el(tag: string, text: string, className?: string): HTMLElement {
  const node = document.createElement(tag);
  node.textContent = text;
  if (className) node.className = className;
  return node;
}

function isRecord(x: unknown): x is Record<string, unknown> {
  return typeof x === "object" && x !== null && !Array.isArray(x);
}

/** The anchor exactly as the bundle reports it: a state text, or the object as JSON. */
export function anchorText(anchor: unknown): string {
  if (anchor === null || anchor === undefined) return "No anchor reported.";
  if (typeof anchor === "string") return anchor;
  return JSON.stringify(anchor, null, 2);
}

/** Bitcoin block fields found in the reported anchor, shown as reported. */
export function bitcoinBlock(anchor: unknown): string | null {
  if (!isRecord(anchor)) return null;
  const parts: string[] = [];
  for (const [key, value] of Object.entries(anchor)) {
    if (/block|height/i.test(key) && value !== null && typeof value !== "object") {
      parts.push(`${key}: ${String(value)}`);
    }
  }
  return parts.length > 0 ? parts.join(", ") : null;
}

function anchorState(anchor: unknown): string {
  if (typeof anchor === "string") return anchor;
  if (isRecord(anchor) && typeof anchor.state === "string") return anchor.state;
  return "";
}

const NEWEST_LIMIT =
  " This check covers the newest version as of the Digest only. A file on its own cannot prove that no later revision exists, so use the online check in the CA view for that.";

export function honestNote(anchor: unknown): string {
  const confirmed = anchorState(anchor) === "confirmed" && bitcoinBlock(anchor) !== null;
  const base = confirmed
    ? "The anchor is reported as confirmed on Bitcoin. This check ran on your machine; the anchor itself is shown as the bundle reports it and is not checked here."
    : "No confirmed anchor is reported. Without a confirmed anchor, a change to the history is not detectable without the operator's help. Once an anchor is confirmed, tampering is detected without the operator's help.";
  return base + NEWEST_LIMIT;
}

// The verified tick, drawn inline in the verified colour.
const TICK =
  '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M4 13l5 5L20 6"/></svg>';

function renderRevisions(result: BundleResult, into: HTMLElement): void {
  const list = document.createElement("ul");
  for (const r of result.revisions) {
    const item = document.createElement("li");
    item.className = r.status;
    if (r.status === "verified") item.insertAdjacentHTML("afterbegin", TICK);
    item.appendChild(
      el("span", `Revision ${r.version ?? "?"} (seq ${r.seq ?? "?"}): ${r.status}`, "label"),
    );
    if (r.reason) item.appendChild(el("span", r.reason, "reason"));
    list.appendChild(item);
  }
  into.appendChild(list);
}

export function renderResult(result: BundleResult, out: HTMLElement): void {
  out.replaceChildren();
  const headline = result.ok
    ? "Every revision verified against the digest in this bundle."
    : "Verification failed. See the reasons below.";
  out.appendChild(el("h2", headline, result.ok ? "verified" : "failed"));
  for (const e of result.bundleErrors) out.appendChild(el("p", e, "failed"));
  renderRevisions(result, out);
  out.appendChild(el("h3", "Anchor, as reported"));
  const block = bitcoinBlock(result.anchor);
  if (block) out.appendChild(el("p", `Bitcoin block: ${block}`));
  out.appendChild(el("pre", anchorText(result.anchor)));
  out.appendChild(el("p", honestNote(result.anchor), "note"));
}

async function onChoose(input: HTMLInputElement, out: HTMLElement): Promise<void> {
  const file = input.files?.[0];
  if (!file) return;
  try {
    const parsed: unknown = JSON.parse(await file.text());
    renderResult(await verifyBundle(parsed), out);
  } catch {
    out.replaceChildren(el("p", "This file is not readable JSON.", "failed"));
  }
}

if (typeof document !== "undefined") {
  const input = document.getElementById("bundle-file");
  const out = document.getElementById("result");
  if (input instanceof HTMLInputElement && out) {
    input.addEventListener("change", () => {
      void onChoose(input, out);
    });
  }
}
