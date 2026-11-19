"use client";
import { navCurrent, SiteHeader } from "@kyrbeis/console-kit";
import { usePathname } from "next/navigation";
import { BASE_PATH, withBase } from "../lib/basePath.js";
import { NAV } from "../lib/nav.js";

export function AppHeader() {
  const path = usePathname();
  const current = navCurrent(path === null ? null : withBase(path));
  return <SiteHeader app="Agent Witness" assetBase={BASE_PATH} nav={NAV} current={current} />;
}
