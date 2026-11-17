"use client";
import { useEffect, useState } from "react";
import { Chip } from "../shapes/Chip.js";
import type { ThemeName } from "../theme.js";
import { readTheme, writeTheme } from "./storage.js";

const CHOICES: ThemeName[] = ["light", "dark", "system"];

export function ThemeSwitch() {
  const [theme, setTheme] = useState<ThemeName>("system");
  useEffect(() => setTheme(readTheme()), []);
  const choose = (next: ThemeName) => {
    setTheme(next);
    writeTheme(next);
    document.documentElement.dataset.theme = next;
  };
  return (
    <div role="group" aria-label="Theme">
      {CHOICES.map((name) => (
        <Chip key={name} pressed={theme === name} onClick={() => choose(name)}>
          {name}
        </Chip>
      ))}
    </div>
  );
}
