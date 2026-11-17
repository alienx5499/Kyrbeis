"use client";
import {
  ApiError,
  Button,
  EmptyView,
  ErrorView,
  FIXED_ERROR,
  LoadingView,
  TamperAlarm,
} from "@kyrbeis/console-kit";
import { useState } from "react";
import { getSandbox, postSandbox } from "../../lib/sandbox/client.js";
import type { SandboxView } from "../../lib/sandbox/load.js";
import { unhostedFindings } from "../../lib/sandbox/rows.js";
import { SandboxRows } from "./SandboxRows.js";

/** The two browser calls; tests pass fakes. */
export interface DbaFetchers {
  create: () => Promise<{ id: string }>;
  load: (id: string) => Promise<SandboxView>;
}

const REAL: DbaFetchers = { create: () => postSandbox(), load: (id) => getSandbox(id) };

type State =
  | { kind: "idle" }
  | { kind: "busy" }
  | { kind: "error"; error: ApiError }
  | { kind: "done"; view: SandboxView };

/** Be the DBA (D14): create a sandbox, read it back, show the alarm at the altered row. */
export function DbaFlow({ api = REAL }: { api?: DbaFetchers }) {
  const [state, setState] = useState<State>({ kind: "idle" });

  async function start() {
    setState({ kind: "busy" });
    try {
      const { id } = await api.create();
      setState({ kind: "done", view: await api.load(id) });
    } catch (e) {
      setState({ kind: "error", error: e instanceof ApiError ? e : FIXED_ERROR });
    }
  }

  return (
    <div className="kk-home kk-dba">
      <section className="kk-section" aria-labelledby="dba-title">
        <h1 id="dba-title">Be the DBA</h1>
        <p>
          You are the database admin. The server has already changed one row on a throwaway ledger,
          straight in Postgres. Nothing stopped it. The change is detected, not prevented, and it is
          shown at the exact row.
        </p>
        <p className="kk-note">
          Once an anchor is confirmed on Bitcoin, a rewrite cannot pass without being detected.
        </p>
        <div>
          <Button variant="danger" onClick={() => void start()} disabled={state.kind === "busy"}>
            Create a sandbox
          </Button>
        </div>
      </section>
      <section className="kk-section" aria-live="polite">
        {state.kind === "busy" ? <LoadingView label="Creating the sandbox" /> : null}
        {state.kind === "error" ? <ErrorView error={state.error} /> : null}
        {state.kind === "done" ? <Result view={state.view} /> : null}
      </section>
    </div>
  );
}

/**
 * Any finding is always shown. One a listed row can host goes under that row (SandboxRows);
 * the rest, and a clean or incomplete report, go at the top of the result.
 */
function Result({ view }: { view: SandboxView }) {
  const { report, rows } = view;
  const unhosted = unhostedFindings(rows, report.findings);
  const incompleteInfo = !report.complete || report.truncated || report.incomplete.length > 0;
  const showTop = report.findings.length === 0 || unhosted.length > 0 || incompleteInfo;
  return (
    <>
      {showTop ? <TamperAlarm report={{ ...report, findings: unhosted }} /> : null}
      {rows.length === 0 ? (
        <EmptyView message="The sandbox has no rows to show." />
      ) : (
        <SandboxRows view={view} />
      )}
    </>
  );
}
