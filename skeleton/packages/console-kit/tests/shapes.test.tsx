// @vitest-environment jsdom
// proves D4.1, D4.2, D4.3, D4.5, D4.6, D4.7, D4.8, D4.10, NFR.2
import { cleanup, render } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it } from "vitest";
import { shapesCss } from "../src/css/shapes.js";
import { Button } from "../src/shapes/Button.js";
import { Card } from "../src/shapes/Card.js";
import { Chip } from "../src/shapes/Chip.js";
import { Plate } from "../src/shapes/Plate.js";
import { StepNumber } from "../src/shapes/StepNumber.js";
import { styles } from "../src/styles.js";
import { ruleBody } from "./support/css.js";

afterEach(cleanup);

describe("Card (D4.1)", () => {
  it("renders a kk-card, with the alarm tone as a class", () => {
    const { container } = render(<Card>body</Card>);
    expect(container.querySelector(".kk-card")?.textContent).toBe("body");
    const alarm = render(<Card tone="alarm">x</Card>).container;
    expect(alarm.querySelector(".kk-card.kk-card-alarm")).not.toBeNull();
  });
});

describe("Button (D4.2, D4.3)", () => {
  it("defaults to primary and sets each variant class", () => {
    expect(
      render(<Button>go</Button>).container.querySelector("button.kk-btn.kk-btn-primary"),
    ).not.toBeNull();
    for (const v of ["secondary", "danger", "quiet"] as const) {
      const { container } = render(<Button variant={v}>go</Button>);
      expect(container.querySelector(`.kk-btn.kk-btn-${v}`)).not.toBeNull();
    }
  });
  it("renders an anchor when given an href and passes attributes through", () => {
    const { container } = render(
      <Button href="/dba" variant="danger">
        Be the DBA
      </Button>,
    );
    const a = container.querySelector("a.kk-btn");
    expect(a?.getAttribute("href")).toBe("/dba");
    const b = render(
      <Button type="submit" disabled>
        x
      </Button>,
    ).container.querySelector("button");
    expect(b?.getAttribute("type")).toBe("submit");
    expect(b?.disabled).toBe(true);
  });
  it("is a button of type button unless told otherwise", () => {
    expect(
      render(<Button>x</Button>)
        .container.querySelector("button")
        ?.getAttribute("type"),
    ).toBe("button");
  });
});

describe("Chip (D4.5, D4.6)", () => {
  it("exposes the selected state through aria-pressed", () => {
    expect(
      render(<Chip pressed>on</Chip>)
        .container.querySelector(".kk-chip")
        ?.getAttribute("aria-pressed"),
    ).toBe("true");
    expect(
      render(<Chip pressed={false}>off</Chip>)
        .container.querySelector(".kk-chip")
        ?.getAttribute("aria-pressed"),
    ).toBe("false");
  });
});

describe("Plate (D4.7)", () => {
  it("shows the picture, a caption under it and tilts left by default", () => {
    const { container } = render(
      <Plate caption="the quarry">
        <img alt="a quarry" src="/a.png" />
      </Plate>,
    );
    const fig = container.querySelector("figure.kk-plate");
    expect(fig?.classList.contains("kk-plate-right")).toBe(false);
    expect(fig?.querySelector("img")).not.toBeNull();
    expect(fig?.querySelector("figcaption")?.textContent).toBe("the quarry");
    expect(fig?.lastElementChild?.tagName).toBe("FIGCAPTION");
  });
  it("tilts right on request", () => {
    const { container } = render(
      <Plate caption="c" tilt="right">
        <span />
      </Plate>,
    );
    expect(container.querySelector("figure.kk-plate.kk-plate-right")).not.toBeNull();
  });
});

describe("StepNumber (D4.8)", () => {
  it("holds the number in a kk-step circle", () => {
    const { container } = render(<StepNumber n={3} />);
    expect(container.querySelector(".kk-step")?.textContent).toBe("3");
  });
});

describe("shapes css (D4.1 to D4.8, D4.10, NFR.2)", () => {
  it("is part of styles, before the reduced-motion block", () => {
    expect(styles).toContain(shapesCss);
    expect(styles.indexOf(shapesCss)).toBeLessThan(
      styles.search(/@media\s*\(prefers-reduced-motion/),
    );
    expect(styles.trimEnd().endsWith("}}")).toBe(true);
  });
  it("uses the spec numbers, each inside its own rule", () => {
    const card = ruleBody(shapesCss, ".kk-card");
    expect(card).toContain("border-radius:255px 14px 225px 14px / 14px 225px 14px 255px");
    expect(card).toContain("padding:var(--space-4) var(--space-5)");
    expect(card).toContain("3px 4px 0");
    expect(card).toContain("15%");
    const btn = ruleBody(shapesCss, ".kk-root .kk-btn");
    expect(btn).toContain("border:2.5px solid");
    expect(btn).toContain("border-radius:18px 6px 16px 8px / 8px 16px 6px 18px");
    expect(btn).toContain("3px 3px 0 var(--color-text)");
    expect(btn).toContain("min-height:44px");
    const chip = ruleBody(shapesCss, ".kk-root .kk-chip");
    expect(chip).toContain("border-radius:14px 4px 12px 6px / 6px 12px 4px 14px");
    expect(chip).toContain("min-height:36px");
    const plate = ruleBody(shapesCss, ".kk-plate");
    expect(plate).toContain("padding:10px");
    expect(plate).toContain("border-radius:6px 14px 8px 12px / 12px 6px 14px 8px");
    expect(plate).toContain("4px 5px 0");
    expect(plate).toContain("18%");
    expect(plate).toContain("rotate(-1deg)");
    expect(ruleBody(shapesCss, ".kk-plate-right")).toContain("rotate(1deg)");
    expect(ruleBody(shapesCss, ".kk-plate::before,.kk-plate::after")).toContain(
      "var(--color-tape)",
    );
    expect(ruleBody(shapesCss, ".kk-step")).toContain("width:38px");
    expect(ruleBody(shapesCss, '.kk-root .kk-chip[aria-pressed="false"]')).toContain("dashed");
    expect(shapesCss).toContain('[aria-pressed="true"]');
  });
  it("puts text on amber in paper in dark and ink in light (4.5:1)", () => {
    expect(shapesCss).toContain("--kk-on-amber:var(--color-text)");
    expect(shapesCss).toContain("--kk-on-amber:var(--color-bg)");
    expect(shapesCss).toMatch(
      /\[data-theme="dark"\][^{]*\.kk-chip\{--kk-on-amber:var\(--color-bg\)/,
    );
    expect(shapesCss).toMatch(/prefers-color-scheme: dark/);
  });
  it("uses variables for colour, no inline styles, no hex or rgb literals", () => {
    expect(shapesCss).not.toMatch(/style=/);
    expect(shapesCss).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(shapesCss).not.toMatch(/rgba?\(/);
  });
  it("renders no style attribute in any shape", () => {
    const html = renderToStaticMarkup(
      <div>
        <Card>a</Card>
        <Button variant="quiet">b</Button>
        <Chip pressed>c</Chip>
        <Plate caption="d" tilt="right">
          <img alt="" src="/x.png" />
        </Plate>
        <StepNumber n={1} />
      </div>,
    );
    expect(html).not.toMatch(/\sstyle=/);
  });
  const SWITCH_OFF = '.kk-theme-switch .kk-chip[aria-pressed="false"]';
  it("theme_switch_unselected_is_plain_ink_outline (H21.7)", () => {
    const off = ruleBody(shapesCss, SWITCH_OFF);
    expect(off).toContain("border:2px solid var(--color-text)");
    expect(off).not.toContain("dashed");
    expect(off).not.toMatch(/blue|link/);
    expect(off).toContain("background:var(--color-surface)");
    expect(off).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    // the shared chip keeps its own look; the rule is scoped to the switch
    expect(ruleBody(shapesCss, '.kk-root .kk-chip[aria-pressed="false"]')).toContain("dashed");
    expect(shapesCss.indexOf(SWITCH_OFF)).toBeGreaterThan(
      shapesCss.indexOf('.kk-root .kk-chip[aria-pressed="false"]'),
    );
  });
  it("theme_switch_selected_keeps_amber_fill (H21.8)", () => {
    const on = ruleBody(
      shapesCss,
      '.kk-root .kk-chip:hover,.kk-root .kk-chip[aria-pressed="true"]',
    );
    expect(on).toContain("background:var(--color-amber)");
    expect(on).toContain("color:var(--kk-on-amber)");
    expect(ruleBody(shapesCss, SWITCH_OFF)).not.toContain("--color-amber");
  });
});
