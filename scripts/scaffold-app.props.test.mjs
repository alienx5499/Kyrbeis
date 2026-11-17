// Property tests for the scaffold script, 256 cases each, seeded. Seeds of failures are kept in
// scripts/regressions/scaffold-app.txt. Written before the script (task 4.1).
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";
import {
  between,
  forAll,
  listFiles,
  makeWorkspace,
  nameRule,
  pick,
  pnpmLines,
  removeWorkspace,
  runScaffold,
  treeHash,
  VALIDATE,
  validName,
} from "./support/scaffold-env.mjs";

const NAME_CHARS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-./ ";
const KEBAB_CHARS = "abcdefghijklmnopqrstuvwxyz0123456789--";

function withWorkspace(opts, body) {
  const dir = makeWorkspace(opts);
  try {
    body(dir);
  } finally {
    removeWorkspace(dir);
  }
}

function randomName(rand) {
  const alphabet = rand() < 0.6 ? KEBAB_CHARS : NAME_CHARS;
  return Array.from({ length: between(rand, 0, 80) }, () => pick(rand, alphabet)).join("");
}

test("property: refusals write nothing", () => {
  // proves K2.8
  // Feature: kiro-kit, Property 1
  forAll((rand) => {
    withWorkspace({}, (dir) => {
      const outside = fs.mkdtempSync(path.join(os.tmpdir(), "kyrbeis-scaffold-out-"));
      try {
        const kind = pick(rand, ["existing", "bad", "escape", "symlink"]);
        let name;
        if (kind === "existing") {
          name = validName(rand);
          fs.mkdirSync(path.join(dir, "apps", name));
          fs.writeFileSync(path.join(dir, "apps", name, "extra.txt"), "x");
        } else if (kind === "bad") {
          do name = randomName(rand);
          while (nameRule(name));
        } else if (kind === "escape") {
          name = pick(rand, [`../${validName(rand)}`, path.join(outside, validName(rand))]);
        } else {
          name = validName(rand);
          fs.symlinkSync(outside, path.join(dir, "apps", name));
        }
        const before = [treeHash(dir), treeHash(outside)];
        const res = runScaffold(dir, name);
        assert.notEqual(res.status, 0, `${kind} ${JSON.stringify(name)} was accepted`);
        assert.notEqual(`${res.stderr}${res.stdout}`.trim(), "", "a cause must be printed");
        assert.doesNotMatch(
          res.stderr,
          /Cannot find module|MODULE_NOT_FOUND/,
          "the script must exist",
        );
        assert.deepEqual([treeHash(dir), treeHash(outside)], before, `${kind} changed the tree`);
      } finally {
        removeWorkspace(outside);
      }
    });
  });
});

test("property: checkName equals the independent rule", async () => {
  // proves K2.9
  // Feature: kiro-kit, Property 2
  const { checkName } = await import(pathToFileURL(VALIDATE).href);
  forAll((rand) => {
    const s = randomName(rand);
    const got = checkName(s);
    const accepted = got === true || got?.ok === true || got === undefined || got === null;
    assert.equal(
      accepted,
      nameRule(s),
      `checkName(${JSON.stringify(s)}) returned ${JSON.stringify(got)}`,
    );
  });
});

test("property: a success adds the app once and a second run refuses", () => {
  // proves K2.7
  // Feature: kiro-kit, Property 3
  forAll((rand) => {
    const name = validName(rand);
    withWorkspace({ app: name }, (dir) => {
      const cargoBefore = fs.readFileSync(path.join(dir, "Cargo.toml"), "utf8");
      const pnpmBefore = pnpmLines(dir);
      const first = runScaffold(dir, name);
      assert.equal(first.status, 0, first.stderr);
      const cargoAfter = fs.readFileSync(path.join(dir, "Cargo.toml"), "utf8");
      const entry = `apps/${name}/crates/*`;
      assert.equal(cargoAfter.split(entry).length - 1, 1, "one crate entry");
      assert.equal(
        cargoAfter.replace(new RegExp(`,?\\s*"${entry.replace("*", "\\*")}"`), ""),
        cargoBefore,
      );
      const added = pnpmLines(dir).filter((l) => !pnpmBefore.includes(l));
      assert.equal(added.length, 1, "one web entry");
      assert.equal(pnpmLines(dir).length, pnpmBefore.length + 1);
      assert.ok(listFiles(path.join(dir, "apps", name)).length > 1, "planned files exist");
      const settled = treeHash(dir);
      const second = runScaffold(dir, name);
      assert.notEqual(second.status, 0, "second run must refuse");
      assert.equal(treeHash(dir), settled, "second run changed the tree");
    });
  });
});

test("property: the Kit copy is byte identical", () => {
  // proves K2.6
  // Feature: kiro-kit, Property 4
  forAll((rand) => {
    const name = validName(rand);
    withWorkspace({ app: name }, (dir) => {
      const kit = path.join(dir, "skeleton", "kiro-kit");
      fs.rmSync(kit, { recursive: true, force: true });
      const sources = new Map();
      for (let i = 0; i < between(rand, 1, 6); i++) {
        const depth = between(rand, 0, 2);
        const parts = Array.from({ length: depth }, () => `d${between(rand, 0, 3)}`);
        const rel = [...parts, `f${i}.bin`].join("/");
        const bytes = Buffer.from(
          Array.from({ length: between(rand, 0, 200) }, () => between(rand, 0, 255)),
        );
        fs.mkdirSync(path.dirname(path.join(kit, rel)), { recursive: true });
        fs.writeFileSync(path.join(kit, rel), bytes);
        sources.set(rel, bytes);
      }
      const res = runScaffold(dir, name);
      assert.equal(res.status, 0, res.stderr);
      const copy = path.join(dir, "apps", name, ".kiro-kit");
      assert.deepEqual(listFiles(copy), [...sources.keys()].sort(), "same paths, no extra file");
      for (const [rel, bytes] of sources)
        assert.ok(fs.readFileSync(path.join(copy, rel)).equals(bytes), `${rel} differs`);
    });
  });
});
