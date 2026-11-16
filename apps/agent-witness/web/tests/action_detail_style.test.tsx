// @vitest-environment jsdom
// proves D6, NFR.2
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ActionDetailView } from "../src/components/ActionDetailView.js";
import { detailWith } from "./support/fixtures.js";

afterEach(cleanup);

describe("action_detail_has_no_inline_style", () => {
  it("uses Kit cards and no style attribute or old card class", () => {
    const { container } = render(<ActionDetailView detail={detailWith()} />);
    expect(container.innerHTML).not.toContain("style=");
    expect(container.querySelector("section.card, .card:not(.kk-card)")).toBeNull();
    expect(container.querySelectorAll(".kk-wrap > .kk-card")).toHaveLength(3);
  });
});
