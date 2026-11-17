import { baseCss } from "./css/base.js";
import { componentsCss } from "./css/components.js";
import { headerCss } from "./css/header.js";
import { layoutCss } from "./css/layout.js";
import { marksCss } from "./css/marks.js";
import { motionCss } from "./css/motion.js";
import { proofCss } from "./css/proof.js";
import { recordCss } from "./css/record.js";
import { shapesCss } from "./css/shapes.js";
import { themeBlocks } from "./tokens.js";

/** One stylesheet: theme blocks first, then rules that use var(--…) only. The reduced-motion block stays last. */
export const styles = [
  themeBlocks(),
  baseCss,
  marksCss,
  shapesCss,
  proofCss,
  componentsCss,
  headerCss,
  layoutCss,
  recordCss,
  motionCss,
].join("\n");
