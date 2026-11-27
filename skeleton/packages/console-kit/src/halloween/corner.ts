/** Which viewport corner the theme-switch swarm bursts from. */
export type Corner = "bl" | "br" | "tl" | "tr";
export const CORNERS: readonly Corner[] = ["bl", "br", "tl", "tr"];

/** A random corner, never the same as the last one, so two switches in a row look different. */
export function pickCorner(last: Corner | null, random: () => number = Math.random): Corner {
  const options = CORNERS.filter((c) => c !== last);
  return options[Math.min(options.length - 1, Math.floor(random() * options.length))] ?? "bl";
}

/** Direction signs: the flock is built for bottom-left (right and up); other corners mirror it. */
export function cornerSigns(corner: Corner): { sx: number; sy: number } {
  return { sx: corner.endsWith("r") ? -1 : 1, sy: corner.startsWith("t") ? -1 : 1 };
}

/** Position for the reveal circle's centre, in radial-gradient `at` syntax. */
export function cornerAt(corner: Corner): string {
  return `${corner.endsWith("r") ? "100%" : "0"} ${corner.startsWith("t") ? "0" : "100%"}`;
}
