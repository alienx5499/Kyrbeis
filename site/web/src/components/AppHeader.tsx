"use client";
import { navCurrent, SiteHeader } from "@kyrbeis/console-kit";
import { usePathname } from "next/navigation";
import { NAV } from "../lib/nav.js";

export function AppHeader() {
  const current = navCurrent(usePathname());
  return <SiteHeader nav={NAV} current={current} />;
}
