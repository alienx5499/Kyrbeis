// Shared checks for the empty, loading and error state tests.
import { screen } from "@testing-library/react";
import { expect } from "vitest";
import { ApiError } from "../../src/api.js";

export function leakyError(): ApiError {
  return Object.assign(new ApiError("boom_code", "Boom message."), {
    stack: "STACK-TRACE-LEAK at /src/secret.ts:1",
    detail: "SQL-LEAK",
    status: 500,
    cause: "CAUSE-LEAK",
  });
}

export function expectCodeAndMessageOnly(container: HTMLElement): void {
  const alerts = container.querySelectorAll('[role="alert"]');
  expect(alerts).toHaveLength(1);
  const text = alerts[0]?.textContent ?? "";
  expect(text).toContain("boom_code");
  expect(text).toContain("Boom message.");
  expect(text.replace("boom_code", "").replace("Boom message.", "").trim()).toBe("");
  const all = container.textContent ?? "";
  for (const leak of ["STACK-TRACE-LEAK", "SQL-LEAK", "CAUSE-LEAK", "secret.ts"]) {
    expect(all).not.toContain(leak);
  }
}

export const FOCUSABLE = "button, a[href], input, select, textarea, [tabindex]";

/** Every control is natively focusable, not tabindex -1, and takes focus. */
export function expectTabReachable(container: HTMLElement): number {
  const controls = Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE));
  for (const el of controls) {
    expect(el.tabIndex, `${el.outerHTML} is not Tab-reachable`).toBeGreaterThanOrEqual(0);
    expect((el as HTMLButtonElement).disabled === true).toBe(false);
    el.focus();
    expect(document.activeElement).toBe(el);
  }
  return controls.length;
}

/** Every control has a non-empty accessible name. */
export function expectAccessibleNames(): void {
  for (const role of ["button", "link", "textbox", "combobox"] as const) {
    const all = screen.queryAllByRole(role);
    const named = screen.queryAllByRole(role, { name: /\S/ });
    expect(named.length, `unnamed ${role}`).toBe(all.length);
  }
}
