import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// Real Rust API replies written by kyrbeis-api/tests/web_fixtures.rs.
// vitest runs from the package root, so resolve from there (the jsdom
// environment replaces the URL class, which rules out import.meta.url).
const DIR = resolve(process.cwd(), "../../fixtures/api");

export function loadFixture(name: string): unknown {
  return JSON.parse(readFileSync(resolve(DIR, `${name}.json`), "utf8"));
}
