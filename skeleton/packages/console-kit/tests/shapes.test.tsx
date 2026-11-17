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
    for (const v of ["secondary", "danger", "ghost"] as const) {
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
  it("uses the spec numbers", () => {
    expect(shapesCss).toContain("border-radius:255px 14px 225px 14px / 14px 225px 14px 255px");
    expect(shapesCss).toContain("padding:16px 18px");
    expect(shapesCss).toContain("3px 4px 0");
    expect(shapesCss).toContain("15%");
    expect(shapesCss).toContain("border:2.5px solid");
    expect(shapesCss).toContain("border-radius:18px 6px 16px 8px / 8px 16px 6px 18px");
    expect(shapesCss).toContain("3px 3px 0 var(--color-text)");
    expect(shapesCss).toContain("min-height:44px");
    expect(shapesCss).toContain("border-radius:14px 4px 12px 6px / 6px 12px 4px 14px");
    expect(shapesCss).toContain("min-height:36px");
    expect(shapesCss).toContain("padding:10px");
    expect(shapesCss).toContain("border-radius:6px 14px 8px 12px / 12px 6px 14px 8px");
    expect(shapesCss).toContain("4px 5px 0");
    expect(shapesCss).toContain("18%");
    expect(shapesCss).toContain("rotate(-1deg)");
    expect(shapesCss).toContain("rotate(1deg)");
    expect(shapesCss).toContain("var(--color-tape)");
    expect(shapesCss).toContain("width:38px");
    expect(shapesCss).toContain("dashed");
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
        <Button variant="ghost">b</Button>
        <Chip pressed>c</Chip>
        <Plate caption="d" tilt="right">
          <img alt="" src="/x.png" />
        </Plate>
        <StepNumber n={1} />
      </div>,
    );
    expect(html).not.toMatch(/\sstyle=/);
  });
});
