// @vitest-environment jsdom
// proves C6.2-C6.7 (findings, clean, incomplete), C8.3 (live region), C8.1 (states), C13.6
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ApiError } from "../src/api.js";
import type { FindingJson, IncompleteJson, ReportJson } from "../src/api-types.js";
import { TamperAlarm } from "../src/components/TamperAlarm.js";
import { componentsCss } from "../src/css/components.js";
import { shapesCss } from "../src/css/shapes.js";
import { ThemeScope } from "../src/theme.js";
import { must } from "./must.js";
import { ruleBody } from "./support/css.js";

afterEach(cleanup);

function report(over: Partial<ReportJson> = {}): ReportJson {
  return { findings: [], incomplete: [], truncated: false, clean: true, complete: true, ...over };
}

function withFindings(findings: unknown[]): ReportJson {
  return report({ findings: findings as FindingJson[], clean: false });
}

function items(container: HTMLElement): string[] {
  return Array.from(container.querySelectorAll("li")).map((li) => li.textContent ?? "");
}

function region(container: HTMLElement): string {
  return container.querySelector("[aria-live]")?.textContent ?? "";
}

const incomplete = (reason: IncompleteJson["reason"]): IncompleteJson => ({
  digest_id: "d9",
  bitcoin_height: 850_000,
  reason,
});

describe("tamper_alarm_names_each_finding_kind (C6.2, C6.3, C6.4, C13.6)", () => {
  it("lists one item per finding, each naming its fields", () => {
    const findings: unknown[] = [
      {
        kind: "revision_altered",
        seq: 4711,
        table: "invoices",
        document_id: "doc-alpha",
        version: 3,
        expected_leaf: "aa".repeat(32),
        actual_leaf: "bb".repeat(32),
      },
      { kind: "revision_missing", seq: 8123 },
      { kind: "revision_injected", seq: 9234 },
      {
        kind: "digest_mismatch",
        digest_id: "dig-mismatch",
        expected_root: "cc".repeat(32),
        actual_root: "dd".repeat(32),
      },
      { kind: "digest_missing", tree_size: 7345 },
      { kind: "tip_regressed", mirrored_size: 6456, stored_size: 5567 },
      { kind: "anchor_mismatch", digest_id: "anc-mismatch", bitcoin_height: 850_321 },
      { kind: "anchor_missing", digest_id: "anc-missing" },
      { kind: "future_kind_xyz", seq: 1 },
    ];
    const { container } = render(<TamperAlarm report={withFindings(findings)} />);
    const li = items(container);
    expect(li).toHaveLength(9);

    for (const needle of ["4711", "invoices", "doc-alpha", "3"]) expect(li[0]).toContain(needle);
    expect(li[1]).toContain("8123");
    expect(li[2]).toContain("9234");
    expect(li[3]).toContain("dig-mismatch");
    expect(li[4]).toContain("7345");
    expect(li[5]).toContain("6456");
    expect(li[5]).toContain("5567");
    expect(li[6]).toContain("anc-mismatch");
    expect(li[6]).toContain("850321");
    expect(li[7]).toContain("anc-missing");
    expect(li[8]?.toLowerCase()).toContain("unknown");
    expect(li[8]).toContain("future_kind_xyz");
  });

  it("never says History matches when findings exist", () => {
    render(<TamperAlarm report={withFindings([{ kind: "revision_missing", seq: 2 }])} />);
    expect(document.body.textContent).not.toContain("History matches");
  });

  it("lists a finding with an unknown kind as unknown, with the kind as text", () => {
    const { container } = render(<TamperAlarm report={withFindings([{ kind: "weird_kind" }])} />);
    const li = items(container);
    expect(li).toHaveLength(1);
    expect(li[0]?.toLowerCase()).toContain("unknown");
    expect(li[0]).toContain("weird_kind");
  });

  it("renders a hostile kind as text, not markup", () => {
    const kind = "<img src=x onerror=alert(1)>";
    const { container } = render(<TamperAlarm report={withFindings([{ kind }])} />);
    expect(container.querySelector("img")).toBeNull();
    expect(items(container)[0]).toContain(kind);
  });
});

describe("tamper_alarm_clean_and_incomplete_states (C6.5, C6.6, C6.7, C8.3, C13.6)", () => {
  it("shows History matches for a clean, complete, untruncated report", () => {
    const { container } = render(<TamperAlarm report={report()} />);
    expect(document.body.textContent).toContain("History matches");
    expect(items(container)).toHaveLength(0);
    expect(region(container)).toContain("History matches");
  });

  const reasons: [IncompleteJson["reason"], RegExp][] = [
    ["headers_disagree", /disagree/i],
    ["headers_unavailable", /unavailable/i],
    ["header_not_found", /not found/i],
  ];
  for (const [reason, words] of reasons) {
    it(`gives the ${reason} reason in words and never shows History matches`, () => {
      const { container } = render(
        <TamperAlarm report={report({ incomplete: [incomplete(reason)], complete: false })} />,
      );
      expect(document.body.textContent).toMatch(/incomplete/i);
      expect(document.body.textContent).toMatch(words);
      expect(document.body.textContent).not.toContain("History matches");
      expect(region(container)).not.toContain("History matches");
    });
  }

  it("names every reason when several are incomplete", () => {
    render(
      <TamperAlarm
        report={report({
          incomplete: [
            incomplete("headers_disagree"),
            incomplete("headers_unavailable"),
            incomplete("header_not_found"),
          ],
          complete: false,
        })}
      />,
    );
    expect(document.body.textContent).toMatch(/disagree/i);
    expect(document.body.textContent).toMatch(/unavailable/i);
    expect(document.body.textContent).toMatch(/not found/i);
  });

  it("shows an incomplete note when truncated, even if clean and complete are true", () => {
    render(<TamperAlarm report={report({ truncated: true })} />);
    expect(document.body.textContent).toMatch(/incomplete/i);
    expect(document.body.textContent).not.toContain("History matches");
  });

  it("shows an incomplete note when complete is false with no listed reasons", () => {
    render(<TamperAlarm report={report({ complete: false })} />);
    expect(document.body.textContent).toMatch(/incomplete/i);
    expect(document.body.textContent).not.toContain("History matches");
  });

  it("does not trust clean=true alone when there are findings", () => {
    const r = report({ findings: [{ kind: "revision_missing", seq: 5 }], clean: true });
    const { container } = render(<TamperAlarm report={r} />);
    expect(document.body.textContent).not.toContain("History matches");
    expect(items(container)).toHaveLength(1);
  });

  it("does not trust clean=true alone when incomplete entries exist", () => {
    const r = report({ incomplete: [incomplete("headers_disagree")], clean: true, complete: true });
    render(<TamperAlarm report={r} />);
    expect(document.body.textContent).not.toContain("History matches");
  });

  it("announces a changed result in the live region", () => {
    const { container, rerender } = render(<TamperAlarm report={report()} />);
    expect(region(container)).toContain("History matches");
    rerender(<TamperAlarm report={withFindings([{ kind: "digest_missing", tree_size: 42 }])} />);
    expect(region(container)).toContain("42");
    expect(region(container)).not.toContain("History matches");
  });
});

describe("TamperAlarm empty, loading and error states (C8.1)", () => {
  it("shows the empty view when there is no report", () => {
    const { container } = render(<TamperAlarm />);
    expect(container.querySelector('[role="status"]')).not.toBeNull();
    expect(document.body.textContent).not.toContain("History matches");
  });

  it("shows the loading view when loading", () => {
    const { container } = render(<TamperAlarm loading />);
    expect(container.querySelector(".spinner")).not.toBeNull();
    expect(document.body.textContent).not.toContain("History matches");
  });

  it("shows only the code and message of an error", () => {
    const { container } = render(
      <TamperAlarm report={report()} error={new ApiError("not_found", "No such ledger.")} />,
    );
    const alert = container.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain("not_found");
    expect(alert?.textContent).toContain("No such ledger.");
    expect(document.body.textContent).not.toContain("History matches");
  });
});

describe("TamperAlarm look (D6.1, D6.4)", () => {
  const altered = {
    kind: "revision_altered",
    seq: 4711,
    table: "invoices",
    document_id: "doc-alpha",
    version: 3,
    expected_leaf: "aa".repeat(32),
    actual_leaf: "bb".repeat(32),
  };

  it("is a red-bordered alarm card on the scar-bg colour", () => {
    const { container } = render(<TamperAlarm report={withFindings([altered])} />);
    expect(container.querySelector(".kk-card.kk-card-alarm")).not.toBeNull();
    expect(componentsCss).toContain(".kk-card-alarm");
    const rule = ruleBody(shapesCss, ".kk-card-alarm");
    expect(rule).toContain("border-color:var(--color-red)");
    expect(rule).toContain("background:var(--color-scar-bg)");
  });

  it("strikes expected_leaf beside actual_leaf and says the hash no longer fits", () => {
    const { container } = render(<TamperAlarm report={withFindings([altered])} />);
    const li = must(container.querySelector("li"));
    const struck = li.querySelector(".kk-mark-tampered");
    expect(struck?.getAttribute("title")).toBe("aa".repeat(32));
    const actual = li.querySelector("code.kk-hex:not(.kk-mark-tampered)");
    expect(actual?.getAttribute("title")).toBe("bb".repeat(32));
    expect(actual?.closest(".kk-mark-tampered")).toBeNull();
    expect(li.textContent).toContain("Copy actual_leaf");
    expect(li.textContent).toContain("hash no longer fits");
  });

  it("renders in both themes with no inline style attribute", () => {
    for (const theme of ["light", "dark"] as const) {
      const { container, unmount } = render(
        <ThemeScope theme={theme}>
          <TamperAlarm report={withFindings([altered])} />
          <TamperAlarm report={report()} />
        </ThemeScope>,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(container.querySelector("[style]")).toBeNull();
      unmount();
    }
  });
});
