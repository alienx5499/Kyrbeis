import type { ThemeName } from "../theme.js";

const SVG = {
  width: 20,
  height: 20,
  viewBox: "0 0 24 24",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  focusable: false,
} as const;

function Sun() {
  return (
    <svg {...SVG} aria-hidden="true">
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5.3 5.3l1.8 1.8M16.9 16.9l1.8 1.8M18.7 5.3l-1.8 1.8M7.1 16.9l-1.8 1.8" />
    </svg>
  );
}

function Moon() {
  return (
    <svg {...SVG} aria-hidden="true">
      <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z" />
    </svg>
  );
}

/** A circle with the left half filled: follows the system. */
function HalfMoon() {
  return (
    <svg {...SVG} aria-hidden="true">
      <circle cx="12" cy="12" r="8.5" />
      <path d="M12 3.5a8.5 8.5 0 0 0 0 17z" fill="currentColor" />
    </svg>
  );
}

/** Sun for light, moon for dark, half-moon for system (shown as auto). */
export function ThemeIcon({ theme }: { theme: ThemeName }) {
  if (theme === "light") return <Sun />;
  if (theme === "dark") return <Moon />;
  return <HalfMoon />;
}
