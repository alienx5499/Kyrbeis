// Prints the app name for the Scaffold_Hook: node scripts/scaffold/name-from-path.mjs < event.json
// The docs do not say which JSON key holds the path, so every string value is checked (K2.1).
import fs from "node:fs";

const APP_FILE = /(?:^|\/)apps\/([^/]+)\/APP\.md$/;

function* strings(value) {
  if (typeof value === "string") yield value;
  else if (Array.isArray(value)) for (const item of value) yield* strings(item);
  else if (value && typeof value === "object")
    for (const item of Object.values(value)) yield* strings(item);
}

export function nameFromEvent(event) {
  for (const text of strings(event)) {
    const hit = APP_FILE.exec(text.replaceAll("\\", "/"));
    if (hit) return hit[1];
  }
  return null;
}

function main() {
  let event;
  try {
    event = JSON.parse(fs.readFileSync(0, "utf8"));
  } catch {
    console.error("name-from-path: stdin is not JSON; expected an event naming apps/<name>/APP.md");
    process.exitCode = 1;
    return;
  }
  const name = nameFromEvent(event);
  if (name === null) {
    console.error("name-from-path: no string value matches apps/<name>/APP.md");
    process.exitCode = 1;
    return;
  }
  console.log(name);
}

main();
