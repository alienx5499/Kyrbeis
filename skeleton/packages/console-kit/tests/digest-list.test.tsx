// @vitest-environment jsdom
// proves D6.1 (DigestList look, both themes, no inline style)
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { DigestJson } from "../src/api-types.js";
import { DigestList } from "../src/components/DigestList.js";
import { ThemeScope } from "../src/theme.js";
import { must } from "./must.js";

afterEach(cleanup);

const digests: DigestJson[] = [
  { id: "d1", tip_seq: 3, tree_size: 4, root: "11".repeat(32), issued_at: "2025-03-01T00:00:00Z" },
  { id: "d2", tip_seq: 6, tree_size: 7, root: "22".repeat(32), issued_at: "2025-03-02T00:00:00Z" },
];

describe("DigestList look (D6.1)", () => {
  it("renders sketch cards in both themes with no inline style", () => {
    for (const theme of ["light", "dark"] as const) {
      const { container, unmount } = render(
        <ThemeScope theme={theme}>
          <DigestList digests={digests} selectedId="d2" />
        </ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(container.querySelector("[style]")).toBeNull();
      expect(container.querySelectorAll("li.kk-card")).toHaveLength(2);
      expect(container.querySelector("select.kk-select")).not.toBeNull();
      unmount();
    }
  });
  it("keeps the select behaviour", () => {
    const onSelectDigest = vi.fn();
    const { container } = render(
      <DigestList digests={digests} selectedId="d2" onSelectDigest={onSelectDigest} />,
    );
    fireEvent.change(must(container.querySelector("select")), { target: { value: "d1" } });
    expect(onSelectDigest).toHaveBeenCalledWith("d1");
  });
});
