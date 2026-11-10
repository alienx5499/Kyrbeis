export interface Tokens {
  color: {
    bg: string;
    surface: string;
    text: string;
    mutedText: string;
    border: string;
    focus: string;
    success: string;
    successText: string;
    warning: string;
    warningText: string;
    ghostBorder: string;
  };
  space: Record<"1" | "2" | "3" | "4" | "5", string>;
  font: { body: string; mono: string; size: Record<"sm" | "md" | "lg" | "xl", string> };
  radius: Record<"sm" | "md" | "lg", string>;
}

const shared = {
  space: { "1": "0.25rem", "2": "0.5rem", "3": "0.75rem", "4": "1rem", "5": "1.5rem" },
  font: {
    body: "system-ui, -apple-system, 'Segoe UI', sans-serif",
    mono: "ui-monospace, 'SF Mono', Menlo, Consolas, monospace",
    size: { sm: "0.875rem", md: "1rem", lg: "1.25rem", xl: "1.5rem" },
  },
  radius: { sm: "4px", md: "8px", lg: "12px" },
} as const;

export const light: Tokens = {
  color: {
    bg: "#f7f8fa",
    surface: "#ffffff",
    text: "#060b14",
    mutedText: "#4a5568",
    border: "#d5dae2",
    focus: "#1d4ed8",
    success: "#2f9e63",
    successText: "#0f6b3a",
    warning: "#c2570c",
    warningText: "#8a3b00",
    ghostBorder: "#8b95a5",
  },
  ...shared,
};

export const dark: Tokens = {
  color: {
    bg: "#0f141b",
    surface: "#171e27",
    text: "#f2f5f8",
    mutedText: "#a3adba",
    border: "#2c3644",
    focus: "#7fb0ff",
    success: "#4cb97f",
    successText: "#5fd08f",
    warning: "#e0954a",
    warningText: "#f0b36a",
    ghostBorder: "#66717f",
  },
  ...shared,
};

function kebab(s: string): string {
  return s.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
}

/** CSS custom-property declarations for one theme, without a selector. */
export function tokensToCss(t: Tokens): string {
  const out: string[] = [];
  for (const [k, v] of Object.entries(t.color)) out.push(`--color-${kebab(k)}:${v};`);
  for (const [k, v] of Object.entries(t.space)) out.push(`--space-${k}:${v};`);
  out.push(`--font-body:${t.font.body};`, `--font-mono:${t.font.mono};`);
  for (const [k, v] of Object.entries(t.font.size)) out.push(`--font-size-${k}:${v};`);
  for (const [k, v] of Object.entries(t.radius)) out.push(`--radius-${k}:${v};`);
  return out.join("");
}
