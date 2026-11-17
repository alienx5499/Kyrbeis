// Workspace edits as pure string functions: one inserted entry each (K2.7).

// Adds `"apps/<name>/crates/*"` to the `members` array of Cargo.toml.
export function addMember(cargoText, name) {
  const entry = `"apps/${name}/crates/*"`;
  if (cargoText.includes(entry)) throw new Error(`Cargo.toml already lists ${entry}`);
  const match = /members\s*=\s*\[([^\]]*)\]/.exec(cargoText);
  if (!match) throw new Error("Cargo.toml has no members array");
  const [whole, inner] = match;
  const open = whole.slice(0, whole.length - inner.length - 1);
  let next;
  if (inner.includes("\n")) {
    const body = inner.replace(/\s+$/, "");
    const indent = /\n([ \t]*)\S/.exec(inner)?.[1] ?? "  ";
    const sep = body.endsWith(",") ? "" : ",";
    next = `${open}${body}${sep}\n${indent}${entry},\n]`;
  } else {
    next = `${open}${inner.trimEnd()}, ${entry}]`;
  }
  return cargoText.replace(whole, () => next);
}

// Adds `  - "apps/<name>/web"` after the last `apps/` line of pnpm-workspace.yaml.
export function addPackage(yamlText, name) {
  const line = `  - "apps/${name}/web"`;
  const lines = yamlText.split("\n");
  if (lines.includes(line)) throw new Error(`pnpm-workspace.yaml already lists apps/${name}/web`);
  let at = -1;
  lines.forEach((l, i) => {
    if (/^\s*-\s*["']?apps\//.test(l)) at = i;
  });
  if (at < 0) at = lines.findIndex((l) => l.startsWith("packages:"));
  if (at < 0) throw new Error("pnpm-workspace.yaml has no packages list");
  lines.splice(at + 1, 0, line);
  return lines.join("\n");
}
