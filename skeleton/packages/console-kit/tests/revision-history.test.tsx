// @vitest-environment jsdom
// proves C4 (rows), C13.5 (superseded rows), C8.1 (states)
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../src/api.js";
import type { RevisionJson } from "../src/api-types.js";
import { RevisionHistory } from "../src/components/RevisionHistory.js";
import { ThemeScope } from "../src/theme.js";
import { must } from "./must.js";

afterEach(cleanup);

function rev(version: number, over: Partial<RevisionJson> = {}): RevisionJson {
  return {
    seq: version * 10,
    table: "invoices",
    document_id: "doc-1",
    version,
    deleted: false,
    superseded: false,
    leaf_hash: "ab".repeat(32),
    canonical: {
      meta: {
        actor: `actor-${version}`,
        reason: `reason-${version}`,
        at: `2025-01-0${version}T10:00:00Z`,
      },
    },
    ...over,
  };
}

const three = [rev(1, { superseded: true }), rev(3), rev(2, { superseded: true })];

function rows(container: HTMLElement): HTMLElement[] {
  return Array.from(container.querySelectorAll<HTMLElement>("li"));
}

describe("revision_history_fades_superseded_rows (C4.2, C13.5)", () => {
  it("gives superseded rows class superseded and the current row class current", () => {
    const { container } = render(<RevisionHistory revisions={three} />);
    const byVersion = new Map(rows(container).map((li) => [li.textContent ?? "", li]));
    expect(byVersion.size).toBe(3);
    const [first, second, third] = rows(container);
    expect(must(first).classList.contains("current")).toBe(true);
    expect(must(first).classList.contains("superseded")).toBe(false);
    for (const li of [must(second), must(third)]) {
      expect(li.classList.contains("superseded")).toBe(true);
      expect(li.classList.contains("current")).toBe(false);
    }
  });
});

describe("RevisionHistory rows (C4.1, C4.3, C4.4)", () => {
  it("lists every revision newest first by version, whatever the input order", () => {
    const { container } = render(<RevisionHistory revisions={three} />);
    const order = rows(container).map((li) => li.textContent ?? "");
    expect(order).toHaveLength(3);
    expect(order[0]).toContain("actor-3");
    expect(order[1]).toContain("actor-2");
    expect(order[2]).toContain("actor-1");
  });

  it("shows version, time, actor and reason on each row", () => {
    const { container } = render(<RevisionHistory revisions={[rev(2)]} />);
    const [row] = rows(container);
    const text = must(row).textContent ?? "";
    expect(text).toMatch(/\b2\b/);
    expect(text).toContain("actor-2");
    expect(text).toContain("reason-2");
    const time = must(row).querySelector("time");
    expect(
      text.includes("2025-01-02T10:00:00Z") ||
        time?.getAttribute("datetime") === "2025-01-02T10:00:00Z",
    ).toBe(true);
  });

  it('shows "No reason given" when the reason is null', () => {
    const r = rev(1, {
      canonical: { meta: { actor: "ca", reason: null, at: "2025-01-01T00:00:00Z" } },
    });
    const { container } = render(<RevisionHistory revisions={[r]} />);
    expect(container.textContent).toContain("No reason given");
  });

  it('shows "unknown" when canonical is null', () => {
    const { container } = render(<RevisionHistory revisions={[rev(1, { canonical: null })]} />);
    expect(container.textContent?.toLowerCase()).toContain("unknown");
    expect(container.textContent).not.toContain("No reason given");
  });

  it('marks deleted rows with "Deleted" and others not', () => {
    const list = [rev(1, { superseded: true }), rev(2, { deleted: true })];
    const { container } = render(<RevisionHistory revisions={list} />);
    const [newest, older] = rows(container);
    expect(must(newest).textContent).toContain("Deleted");
    expect(must(older).textContent).not.toContain("Deleted");
  });
});

describe("RevisionHistory activation (C4.5)", () => {
  it("renders each row as a native button inside the li", () => {
    const { container } = render(<RevisionHistory revisions={three} onSelect={() => {}} />);
    for (const li of rows(container)) {
      const button = li.querySelector("button");
      expect(button).not.toBeNull();
      expect(must(button).getAttribute("type")).toBe("button");
    }
  });

  it("calls onSelect with that revision when the row is clicked", () => {
    const onSelect = vi.fn();
    const { container } = render(<RevisionHistory revisions={three} onSelect={onSelect} />);
    const buttons = container.querySelectorAll("li button");
    fireEvent.click(must(buttons[1])); // second row is version 2
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onSelect).toHaveBeenCalledWith(three[2]);
  });

  it("is reachable by keyboard: a native button takes focus and activates on Enter", () => {
    const onSelect = vi.fn();
    const { container } = render(<RevisionHistory revisions={three} onSelect={onSelect} />);
    const button = container.querySelector<HTMLButtonElement>("li button") as HTMLButtonElement;
    button.focus();
    expect(document.activeElement).toBe(button);
    // jsdom does not turn Enter into a click; browsers do for a native button,
    // so a native, enabled button is what makes Enter work.
    expect(button.tagName).toBe("BUTTON");
    expect(button.disabled).toBe(false);
    fireEvent.click(button);
    expect(onSelect).toHaveBeenCalledWith(three[1]);
  });

  it("does not throw when a row is clicked and no onSelect is given", () => {
    const { container } = render(<RevisionHistory revisions={three} />);
    expect(() => fireEvent.click(must(container.querySelector("li button")))).not.toThrow();
  });
});

describe("RevisionHistory states (C8.1)", () => {
  it("shows the empty view for an empty list and for no list", () => {
    for (const props of [{ revisions: [] }, {}]) {
      const { container, unmount } = render(<RevisionHistory {...props} />);
      expect(container.querySelector("li")).toBeNull();
      expect(container.querySelector('[role="status"]')).not.toBeNull();
      unmount();
    }
  });

  it("shows the loading view while loading", () => {
    const { container } = render(<RevisionHistory loading />);
    expect(container.querySelector('[role="status"]')?.textContent).toMatch(/loading/i);
    expect(container.querySelector("li")).toBeNull();
  });

  it("shows the error code and message when an error is given", () => {
    const error = new ApiError("not_found", "no such document");
    const { container } = render(<RevisionHistory revisions={three} error={error} />);
    const alert = container.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain("not_found");
    expect(alert?.textContent).toContain("no such document");
    expect(container.querySelector("li")).toBeNull();
  });
});

describe("RevisionHistory look (D6.1)", () => {
  it("renders sketch rows in both themes with no inline style", () => {
    for (const theme of ["light", "dark"] as const) {
      const { container, unmount } = render(
        <ThemeScope theme={theme}>
          <RevisionHistory revisions={three} />
        </ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(container.querySelector("[style]")).toBeNull();
      const [first, second] = rows(container);
      expect(must(first).classList.contains("kk-rev-current")).toBe(true);
      expect(must(second).classList.contains("kk-rev-superseded")).toBe(true);
      unmount();
    }
  });
  it("strikes a deleted row with the tampered mark and its word", () => {
    const { container } = render(<RevisionHistory revisions={[rev(2, { deleted: true })]} />);
    expect(container.querySelector(".kk-mark-tampered")?.textContent).toContain("Deleted");
  });
});
