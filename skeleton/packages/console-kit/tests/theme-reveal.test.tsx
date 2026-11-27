// @vitest-environment jsdom
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { motionCss } from "../src/css/motion.js";
import { BatSwarm } from "../src/halloween/BatSwarm.js";
import { batFlock } from "../src/halloween/batFlock.js";
import { cornerAt, pickCorner } from "../src/halloween/corner.js";
import { THEME_KEY } from "../src/theme/boot.js";
import { ThemeSwitch } from "../src/theme/ThemeSwitch.js";

const root = document.documentElement;

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  localStorage.clear();
  delete root.dataset.theme;
  Reflect.deleteProperty(document, "startViewTransition");
});

const media = (reduce: boolean) =>
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: reduce && query.includes("reduce"),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));

function stubTransition() {
  let settle: () => void = () => {};
  const finished = new Promise<void>((resolve) => {
    settle = resolve;
  });
  const start = vi.fn((update: () => void) => {
    update();
    return { finished };
  });
  Object.defineProperty(document, "startViewTransition", { value: start, configurable: true });
  return { start, settle };
}

const swarm = () => document.querySelector("[data-swarm]");

describe("bat swarm theme switch", () => {
  it("changes the theme inside one view transition and mounts the swarm", () => {
    media(false);
    const { start } = stubTransition();
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    expect(start).toHaveBeenCalledTimes(1);
    expect(localStorage.getItem(THEME_KEY)).toBe("dark");
    expect(root.dataset.theme).toBe("dark");
    expect(swarm()).not.toBeNull();
  });

  it("skips the transition and the swarm under reduced motion", () => {
    media(true);
    const { start } = stubTransition();
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    expect(start).not.toHaveBeenCalled();
    expect(root.dataset.theme).toBe("dark");
    expect(swarm()).toBeNull();
  });

  it("switches instantly without startViewTransition", () => {
    media(false);
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    expect(localStorage.getItem(THEME_KEY)).toBe("dark");
    expect(swarm()).toBeNull();
  });

  it("unmounts the swarm when the transition has finished", async () => {
    media(false);
    const { settle } = stubTransition();
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    expect(swarm()).not.toBeNull();
    await act(async () => {
      settle();
    });
    expect(swarm()).toBeNull();
  });

  it("unmounts the swarm after 1.2 s even if finished never settles", () => {
    media(false);
    stubTransition();
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    act(() => {
      vi.advanceTimersByTime(1200);
    });
    expect(swarm()).toBeNull();
  });

  it("preloads the three poses once, on first hover", () => {
    media(false);
    const made: string[] = [];
    vi.stubGlobal(
      "Image",
      class {
        set src(value: string) {
          made.push(value);
        }
      },
    );
    const { getByRole } = render(<ThemeSwitch assetBase="/app" />);
    fireEvent.pointerEnter(getByRole("button"));
    fireEvent.focus(getByRole("button"));
    expect(made).toEqual(["/app/bats/bat-0.webp", "/app/bats/bat-1.webp", "/app/bats/bat-2.webp"]);
  });
});

describe("BatSwarm", () => {
  it("renders 28 bats in identical places on every render", () => {
    const first = render(<BatSwarm />);
    const a = first.container.innerHTML;
    first.unmount();
    const second = render(<BatSwarm />);
    expect(second.container.querySelectorAll("[data-swarm-bat]")).toHaveLength(28);
    expect(second.container.innerHTML).toBe(a);
  });

  it("gives echoes to near bats only", () => {
    const { container } = render(<BatSwarm />);
    const flock = batFlock();
    const echoes = [...container.querySelectorAll<HTMLElement>("[data-swarm-echo]")];
    const near = flock.filter((bat) => bat.z > 0.45);
    expect(near.length).toBeGreaterThan(0);
    expect(near.length).toBeLessThan(flock.length);
    expect(echoes).toHaveLength(near.length * 2);
    for (const echo of echoes)
      expect(flock[Number(echo.dataset.swarmEcho)]?.z).toBeGreaterThan(0.45);
  });

  it("uses the seeded generator: the same flock every call, scouts first", () => {
    expect(batFlock()).toEqual(batFlock());
    const [first, ...rest] = batFlock();
    expect(first?.delay).toBe(0);
    for (const scout of batFlock().slice(0, 4)) expect(scout.z).toBeLessThan(0.35);
    expect(rest).toHaveLength(27);
  });
});

describe("theme reveal css", () => {
  it("grows the new theme from the bottom-left corner behind the bats", () => {
    expect(motionCss).toContain(
      '@property --kk-r{syntax:"<length>";inherits:false;initial-value:0px}',
    );
    expect(motionCss).toContain(
      "radial-gradient(circle at var(--kk-at,0 100%),black var(--kk-r),transparent calc(var(--kk-r) + 2px))",
    );
    expect(motionCss).toContain("kk-reveal .78s cubic-bezier(.55,0,1,.45) .05s both");
    expect(motionCss).toContain("@keyframes kk-reveal{from{--kk-r:0px}to{--kk-r:150vmax}}");
    expect(motionCss).toContain("::view-transition-old(root){animation:none;z-index:-1}");
    expect(motionCss).toContain(
      "::view-transition-group(kk-bats),::view-transition-old(kk-bats),::view-transition-new(kk-bats){animation:none}",
    );
    expect(motionCss).toContain("view-transition-name:kk-bats");
    expect(motionCss).toContain('[data-theme="dark"] .kk-swarm{filter:invert(.9)}');
  });

  it("picks a random corner but never the same one twice in a row", () => {
    expect(pickCorner(null, () => 0)).toBe("bl");
    for (const r of [0, 0.4, 0.99]) expect(pickCorner("bl", () => r)).not.toBe("bl");
    expect(pickCorner("tr", () => 0.999)).toBe("tl");
    expect(cornerAt("tr")).toBe("100% 0");
    expect(cornerAt("bl")).toBe("0 100%");
  });

  it("mirrors the flock for the corner it bursts from", () => {
    const { container: a } = render(<BatSwarm corner="bl" />);
    const { container: b } = render(<BatSwarm corner="tr" />);
    const at = (c: HTMLElement) =>
      (c.querySelector<HTMLElement>("[data-swarm-bat='5']") as HTMLElement).style;
    expect(b.querySelector("[data-corner]")?.getAttribute("data-corner")).toBe("tr");
    expect(parseFloat(at(b).getPropertyValue("--tx"))).toBeCloseTo(
      -parseFloat(at(a).getPropertyValue("--tx")),
    );
    expect(parseFloat(at(b).getPropertyValue("--ty"))).toBeCloseTo(
      -parseFloat(at(a).getPropertyValue("--ty")),
    );
  });

  it("points the reveal at the chosen corner before the transition starts", () => {
    media(false);
    stubTransition();
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    const first = root.style.getPropertyValue("--kk-at");
    expect(["0 100%", "100% 100%", "0 0", "100% 0"]).toContain(first);
    expect(swarm()?.getAttribute("data-corner")).toBeTruthy();
  });

  it("keeps the reduced-motion block last", () => {
    const reduce = motionCss.lastIndexOf("@media (prefers-reduced-motion: reduce)");
    expect(motionCss.indexOf("@keyframes kk-reveal")).toBeLessThan(reduce);
    expect(motionCss.indexOf(".kk-swarm{")).toBeLessThan(reduce);
    expect(motionCss.slice(reduce)).toContain("::view-transition-new(root)");
  });
});
