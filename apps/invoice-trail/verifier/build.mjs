// Builds verify.html: bundles src/ui.ts and the @kyrbeis/hash code into one inline script.
// `buildHtml()` returns the text; running this file directly writes verify.html next to it.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = dirname(fileURLToPath(import.meta.url));

export async function buildHtml() {
  const result = await build({
    entryPoints: [join(root, "src", "ui.ts")],
    bundle: true,
    // Resolve the shared hash code from its source in this repository.
    alias: {
      "@kyrbeis/hash": join(
        root,
        "..",
        "..",
        "..",
        "skeleton",
        "packages",
        "hash",
        "src",
        "index.ts",
      ),
    },
    write: false,
    format: "iife",
    platform: "browser",
    target: "es2022",
    minify: true,
    legalComments: "none",
    charset: "ascii",
  });
  const script = result.outputFiles[0].text.replaceAll("</script", "<\\/script");
  const template = readFileSync(join(root, "src", "template.html"), "utf8");
  const style = readFileSync(join(root, "src", "style.css"), "utf8");
  return template
    .replace("/*STYLE*/", () => style.trim())
    .replace("/*SCRIPT*/", () => script.trim());
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  writeFileSync(join(root, "verify.html"), await buildHtml());
}
