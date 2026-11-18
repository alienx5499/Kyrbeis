import type { ThemeName } from "../theme.js";

const ORDER: ThemeName[] = ["light", "dark", "system"];

/** The theme after this one: light, dark, system, light. */
export function nextTheme(theme: ThemeName): ThemeName {
  const at = ORDER.indexOf(theme);
  return ORDER[(at + 1) % ORDER.length] ?? "light";
}

/** The stored value `system` is shown to people as "auto". */
function shown(theme: ThemeName): string {
  return theme === "system" ? "auto" : theme;
}

/** Accessible name and tooltip, for example "Theme: dark. Switch to auto". */
export function themeLabel(theme: ThemeName): string {
  return `Theme: ${shown(theme)}. Switch to ${shown(nextTheme(theme))}`;
}
