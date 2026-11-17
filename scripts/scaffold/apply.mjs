// Writes a finished plan. Runs only after every check passed. If a write fails, the files
// this run created are removed and the workspace files are restored.
import fs from "node:fs";
import path from "node:path";

export function applyPlan({ root, name, plan }) {
  const appDir = path.join(root, "apps", name);
  const createdFiles = [];
  const createdDirs = [];
  const appExisted = fs.existsSync(appDir);
  const mkdir = (dir) => {
    const missing = [];
    for (let d = dir; !fs.existsSync(d); d = path.dirname(d)) missing.push(d);
    fs.mkdirSync(dir, { recursive: true });
    createdDirs.push(...missing);
  };
  const restored = [];
  try {
    mkdir(appDir);
    for (const f of plan.files) {
      const target = path.join(appDir, ...f.path.split("/"));
      mkdir(path.dirname(target));
      fs.writeFileSync(target, f.bytes, { flag: "wx" });
      createdFiles.push(target);
    }
    for (const e of plan.edits) {
      fs.writeFileSync(path.join(root, e.file), e.after);
      restored.push(e);
    }
  } catch (err) {
    for (const e of restored) fs.writeFileSync(path.join(root, e.file), e.before);
    for (const f of createdFiles) fs.rmSync(f, { force: true });
    for (const d of createdDirs.filter((x) => !(appExisted && x === appDir))) {
      fs.rmSync(d, { recursive: true, force: true });
    }
    throw err;
  }
}
