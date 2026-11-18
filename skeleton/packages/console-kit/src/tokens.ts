export interface Tokens {
  color: {
    // Old keys, mapped onto the sketchbook palette.
    bg: string; // paper
    surface: string; // card
    text: string; // ink
    mutedText: string; // ink-soft
    border: string; // ink
    focus: string;
    success: string; // blue
    successText: string;
    warning: string; // red
    warningText: string;
    supersededBorder: string;
    // New keys.
    paperEdge: string;
    blue: string;
    red: string; // marks and borders only
    redText: string; // red as text: 4.5:1 on paper, card, scar and highlighter
    amber: string;
    amberSoft: string;
    tape: string;
    scarBg: string;
  };
  space: Record<"1" | "2" | "3" | "4" | "5", string>;
  font: { body: string; mono: string; size: Record<"sm" | "md" | "lg" | "xl", string> };
  radius: Record<"sm" | "md" | "lg", string>;
}

const shared = {
  space: { "1": "0.25rem", "2": "0.5rem", "3": "0.75rem", "4": "1rem", "5": "1.5rem" },
  font: {
    body: "'Comic Sans MS', cursive",
    mono: "ui-monospace, 'SF Mono', Menlo, Consolas, monospace",
    size: { sm: "0.875rem", md: "1.125rem", lg: "1.25rem", xl: "1.5rem" },
  },
  radius: { sm: "4px", md: "8px", lg: "12px" },
} as const;

export const light: Tokens = {
  color: {
    bg: "#e4e5e3",
    surface: "#f4f5f4",
    text: "#14161c",
    mutedText: "#4a4d55",
    border: "#14161c",
    focus: "#2f5fd0",
    success: "#2a55bd",
    successText: "#2a55bd",
    warning: "#b8322a",
    warningText: "#a82c24",
    supersededBorder: "#4a4d55",
    paperEdge: "#d3d5d3",
    blue: "#2a55bd", // 4.5:1 on the amber highlighter too
    red: "#b8322a",
    redText: "#a82c24",
    amber: "#f0c46e",
    amberSoft: "rgba(224,164,58,.28)",
    tape: "rgba(224,164,58,.55)",
    scarBg: "#f5e6e4",
  },
  ...shared,
};

export const dark: Tokens = {
  color: {
    bg: "#14161c",
    surface: "#1c1f26",
    text: "#ece6d6",
    mutedText: "#a9a49a",
    border: "#ece6d6",
    focus: "#8fb0ff",
    success: "#8fb0ff",
    successText: "#8fb0ff",
    warning: "#e0574d",
    warningText: "#ff9a90",
    supersededBorder: "#a9a49a",
    paperEdge: "#22252d",
    blue: "#8fb0ff",
    red: "#e0574d",
    redText: "#ff9a90", // plain red is 4.4:1 on card and 4.0:1 on scar; this lighter red is 5.3:1 or more
    amber: "#e0a43a",
    amberSoft: "rgba(224,164,58,.22)",
    tape: "rgba(224,164,58,.45)",
    scarBg: "#3a1f1d",
  },
  ...shared,
};

function kebab(s: string): string {
  return s.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
}

/** CSS custom-property declarations for one theme, without a selector. Fonts come from next/font. */
export function tokensToCss(t: Tokens): string {
  const out: string[] = [];
  for (const [k, v] of Object.entries(t.color)) out.push(`--color-${kebab(k)}:${v};`);
  for (const [k, v] of Object.entries(t.space)) out.push(`--space-${k}:${v};`);
  for (const [k, v] of Object.entries(t.font.size)) out.push(`--font-size-${k}:${v};`);
  for (const [k, v] of Object.entries(t.radius)) out.push(`--radius-${k}:${v};`);
  return out.join("");
}

/** The jack-o'-lantern palette from the approved mock: the same in light and dark. */
const PUMPKIN: Record<string, string> = {
  body: "#e0843a",
  leaf: "#5c7a3a",
  outline: "#14161c",
  flame: "#ffd36b",
  "flame-2": "#ffb43c",
  "flame-3": "#ffe69a",
  "flame-4": "#ffc65a",
  "flame-5": "#ffa82e",
  "flame-hot": "#fff0b0",
  "ember-1": "#c98a2e",
  "ember-2": "#a8721f",
  "ember-3": "#d9962f",
};
const pumpkinCss = Object.entries(PUMPKIN)
  .map(([k, v]) => `--kk-pk-${k}:${v};`)
  .join("");

/** The four theme blocks: root, forced light, forced dark, and dark when the system asks and nothing is forced. */
export function themeBlocks(): string {
  const l = tokensToCss(light);
  const d = tokensToCss(dark);
  return [
    `:root{${l}${pumpkinCss}color-scheme:light}`,
    `[data-theme="light"]{${l}color-scheme:light}`,
    `[data-theme="dark"]{${d}color-scheme:dark}`,
    `@media (prefers-color-scheme: dark){:root:not([data-theme="light"]):not([data-theme="dark"]){${d}color-scheme:dark}}`,
  ].join("\n");
}
