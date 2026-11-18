// @vitest-environment jsdom
// proves T14.4 (an additive field on a finding is accepted by console-kit)
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { FindingJson, ReportJson } from "../src/api-types.js";
import { describeFinding } from "../src/components/findings.js";
import { TamperAlarm } from "../src/components/TamperAlarm.js";
import { ThemeScope } from "../src/theme.js";

afterEach(cleanup);

const extra = {
  kind: "revision_altered",
  seq: 2,
  table: "invoices",
  document_id: "doc-alpha",
  version: 1,
  expected_leaf: "aa".repeat(32),
  actual_leaf: "bb".repeat(32),
  expected_position: 2,
} as unknown as FindingJson;

describe("extra_finding_field_accepted (console-kit)", () => {
  it("describes and renders a finding that has an unknown extra field", () => {
    expect(describeFinding(extra)).toContain("Revision 2 was altered");
    const report: ReportJson = {
      findings: [extra],
      incomplete: [],
      truncated: false,
      clean: false,
      complete: true,
    };
    const { container } = render(
      <ThemeScope>
        <TamperAlarm report={report} />
      </ThemeScope>,
    );
    expect(container.textContent).toContain("Revision 2 was altered");
    expect(container.textContent?.toLowerCase()).not.toContain("unknown finding");
  });
});
