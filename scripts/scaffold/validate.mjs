// Checks that run before anything is written (K2.8, K2.9). Pure reads; every result is
// `{ ok: true }` or `{ ok: false, message }` with the cause first.
import fs from "node:fs";
import path from "node:path";

const NAME = /^[a-z][a-z0-9]*(-[a-z0-9]+)*$/;
const MAX_NAME = 64;

const refuse = (message) => ({ ok: false, message });

// A name that is a path (separator, dot-dot, absolute, home) leaves apps/ or never was a name.
export function checkPathShape(name) {
  const text = String(name ?? "");
  const leaves =
    text.includes("/") ||
    text.includes("\\") ||
    text.split(/[/\\]/).includes("..") ||
    path.isAbsolute(text) ||
    text.startsWith("~");
  return leaves
    ? refuse("path escapes apps/: the app name must be one folder name, not a path")
    : { ok: true };
}

// kebab-case, 1 to 64 characters, starts with a letter, no double or trailing hyphen.
export function checkName(name) {
  const ok = typeof name === "string" && name.length <= MAX_NAME && NAME.test(name);
  return ok
    ? { ok: true }
    : refuse(
        `invalid name: use 1 to ${MAX_NAME} characters of lower-case letters, digits and single hyphens, starting with a letter`,
      );
}

const inside = (parent, child) => {
  const rel = path.relative(parent, child);
  return rel === "" || (!rel.startsWith("..") && !path.isAbsolute(rel));
};

// The workspace files must exist, apps/ must stay under the root, and apps/<name>/ must be
// absent or hold only APP.md (the file that triggered the hook).
export function checkTarget(root, name) {
  for (const f of ["Cargo.toml", "pnpm-workspace.yaml"]) {
    if (!fs.existsSync(path.join(root, f))) return refuse(`workspace file missing: ${f}`);
  }
  const appsDir = path.join(root, "apps");
  if (fs.existsSync(appsDir)) {
    const real = fs.realpathSync(appsDir);
    if (!inside(fs.realpathSync(root), real)) {
      return refuse("path outside the workspace: apps/ is a link that leaves the root");
    }
  }
  const target = path.join(appsDir, name);
  let stat;
  try {
    stat = fs.lstatSync(target);
  } catch {
    return { ok: true };
  }
  if (stat.isSymbolicLink()) {
    return refuse(`path is a symlink: apps/${name} may point outside apps/`);
  }
  if (!stat.isDirectory()) return refuse(`app already exists: apps/${name} is a file`);
  const extra = fs.readdirSync(target).filter((e) => e !== "APP.md");
  return extra.length > 0
    ? refuse(`app already exists: apps/${name} holds files other than APP.md`)
    : { ok: true };
}

// All checks in order; the first refusal wins.
export function checkAll(root, name) {
  for (const result of [
    () => checkPathShape(name),
    () => checkName(name),
    () => checkTarget(root, name),
  ]) {
    const r = result();
    if (!r.ok) return r;
  }
  return { ok: true };
}
