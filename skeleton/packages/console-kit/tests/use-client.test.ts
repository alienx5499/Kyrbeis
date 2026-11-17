// proves C12.2 (the Kit builds inside a Next.js server component tree)
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const SRC = join(dirname(fileURLToPath(import.meta.url)), "..", "src");
const HOOKS =
  /\b(?:useState|useEffect|useRef|useContext|useReducer|useCallback|useMemo|useId|useSyncExternalStore|useLayoutEffect|useResource)\b/;
const HANDLER_PROP = /\bon[A-Z][A-Za-z]*=\{/;
function needsClient(text: string): boolean {
  return HOOKS.test(text) || HANDLER_PROP.test(text);
}
function startsWithUseClient(text: string): boolean {
  return /^(?:\s*(?:\/\/[^\n]*|\/\*[\s\S]*?\*\/)\s*)*["']use client["'];?/.test(text);
}
function listSources(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...listSources(full));
    else if (/\.(ts|tsx)$/.test(entry.name)) out.push(full);
  }
  return out.sort();
}
describe("console-kit client boundaries", () => {
  it("every file using a React hook or an event handler prop starts with use client", () => {
    const missing = listSources(SRC)
      .map((f) => ({ name: relative(SRC, f), text: readFileSync(f, "utf8") }))
      .filter((f) => needsClient(f.text) && !startsWithUseClient(f.text))
      .map((f) => f.name);
    expect(missing).toEqual([]);
  });
  it("flags a hook file without the directive and accepts one with it", () => {
    const bad = 'import { useState } from "react";\nexport const A = () => useState(0);\n';
    expect(needsClient(bad) && !startsWithUseClient(bad)).toBe(true);
    expect(
      needsClient(`"use client";\n${bad}`) && !startsWithUseClient(`"use client";\n${bad}`),
    ).toBe(false);
    const handler = "export const B = () => <button onClick={() => 1} />;\n";
    expect(needsClient(handler) && !startsWithUseClient(handler)).toBe(true);
  });
  it("does not flag a pure component", () => {
    expect(needsClient("export const C = () => <p>hi</p>;\n")).toBe(false);
  });
});
