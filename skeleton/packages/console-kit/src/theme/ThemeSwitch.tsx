"use client";
import { useEffect, useState } from "react";
import { Chip } from "../shapes/Chip.js";
import type { ThemeName } from "../theme.js";
import { announceTheme, isThemeName, readTheme, THEME_EVENT, writeTheme } from "./storage.js";

const CHOICES: ThemeName[] = ["light", "dark", "system"];

export function ThemeSwitch() {
  const [theme, setTheme] = useState<ThemeName>("system");
  useEffect(() => {
    setTheme(readTheme());
    const onChange = (event: Event) => {
      const next = (event as CustomEvent<unknown>).detail;
      if (isThemeName(next)) setTheme(next);
    };
    window.addEventListener(THEME_EVENT, onChange);
    return () => window.removeEventListener(THEME_EVENT, onChange);
  }, []);
  const choose = (next: ThemeName) => {
    setTheme(next);
    writeTheme(next);
    document.documentElement.dataset.theme = next;
    announceTheme(next);
  };
  return (
    <fieldset className="kk-theme-switch" aria-label="Theme">
      {CHOICES.map((name) => (
        <Chip key={name} pressed={theme === name} onClick={() => choose(name)}>
          {name}
        </Chip>
      ))}
    </fieldset>
  );
}
