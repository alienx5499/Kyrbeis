"use client";
import { type FormEvent, useState } from "react";
import type { ApiClient } from "../api.js";
import type { DigestJson, RevisionJson } from "../api-types.js";
import { defaultDigest } from "../lib/digestPick.js";
import { useResource } from "../lib/useResource.js";
import { Button } from "../shapes/Button.js";
import { type ThemeName, ThemeScope } from "../theme.js";
import { EmptyView } from "../views/StateViews.js";
import { AnchorBadge } from "./AnchorBadge.js";
import { DigestList } from "./DigestList.js";
import { ProofPath } from "./ProofPath.js";
import { RevisionHistory } from "./RevisionHistory.js";
import { TamperAlarm } from "./TamperAlarm.js";

export interface JournalExplorerProps {
  client: ApiClient;
  ledger: string;
  theme?: ThemeName;
}

interface Query {
  table: string;
  id: string;
}

const NO_DIGESTS: DigestJson[] = [];

export function JournalExplorer({ client, ledger, theme }: JournalExplorerProps) {
  const [tableInput, setTableInput] = useState("");
  const [idInput, setIdInput] = useState("");
  const [query, setQuery] = useState<Query | null>(null);
  const [picked, setPicked] = useState<RevisionJson | null>(null);
  const [override, setOverride] = useState<string | null>(null);

  const digests = useResource(() => client.digests(ledger), [client, ledger]);
  const report = useResource(() => client.verify(ledger), [client, ledger]);
  const history = useResource(
    () => (query === null ? Promise.resolve(null) : client.history(ledger, query.table, query.id)),
    [client, ledger, query],
  );

  const digestList = digests.status === "ready" ? digests.data : NO_DIGESTS;
  const revisions = history.status === "ready" ? history.data : null;
  // Before a revision is picked, use the highest seq in the history to pick the default digest.
  const seq = picked?.seq ?? Math.max(0, ...(revisions ?? []).map((r) => r.seq));
  const digest = digestList.find((d) => d.id === override) ?? defaultDigest(digestList, seq);
  const digestId = picked !== null ? digest?.id : undefined;

  const proof = useResource(
    () =>
      picked === null || digestId === undefined
        ? Promise.resolve(null)
        : client.inclusionProof(ledger, picked.seq, digestId),
    [client, ledger, picked, digestId],
  );
  const anchor = useResource(
    () => (digestId === undefined ? Promise.resolve(null) : client.anchor(ledger, digestId)),
    [client, ledger, digestId],
  );

  function open(e: FormEvent) {
    e.preventDefault();
    const table = tableInput.trim();
    const id = idInput.trim();
    if (table === "" || id === "") return;
    setPicked(null);
    setQuery({ table, id });
  }

  return (
    <ThemeScope theme={theme}>
      <section aria-label="Digests">
        <DigestList
          digests={digests.status === "ready" ? digests.data : undefined}
          loading={digests.status === "loading"}
          error={digests.status === "error" ? digests.error : undefined}
          selectedId={digest?.id}
          onSelectDigest={setOverride}
        />
      </section>
      <section aria-label="Tamper check">
        <TamperAlarm
          report={report.status === "ready" ? report.data : undefined}
          loading={report.status === "loading"}
          error={report.status === "error" ? report.error : undefined}
        />
      </section>
      <section aria-label="Document">
        <form onSubmit={open} className="row">
          <label className="kk-field">
            Table
            <input
              className="kk-input"
              type="text"
              value={tableInput}
              onChange={(e) => setTableInput(e.target.value)}
            />
          </label>
          <label className="kk-field">
            Document id
            <input
              className="kk-input"
              type="text"
              value={idInput}
              onChange={(e) => setIdInput(e.target.value)}
            />
          </label>
          <Button type="submit">Show history</Button>
        </form>
        {query === null ? null : (
          <RevisionHistory
            revisions={revisions ?? undefined}
            loading={history.status === "loading"}
            error={history.status === "error" ? history.error : undefined}
            onSelect={setPicked}
          />
        )}
      </section>
      {picked === null ? null : (
        <section aria-label="Proof and anchor">
          {digestId === undefined || digest === undefined ? (
            <EmptyView message="No digest covers this revision yet." />
          ) : (
            <>
              <ProofPath
                revision={picked}
                proof={proof.status === "ready" ? (proof.data ?? undefined) : undefined}
                digest={digest}
                loading={proof.status === "loading"}
                error={proof.status === "error" ? proof.error : undefined}
              />
              <AnchorBadge
                anchor={anchor.status === "ready" ? (anchor.data ?? undefined) : undefined}
                loading={anchor.status === "loading"}
                error={anchor.status === "error" ? anchor.error : undefined}
                expected={{ id: digest.id, root: digest.root }}
              />
            </>
          )}
        </section>
      )}
    </ThemeScope>
  );
}
