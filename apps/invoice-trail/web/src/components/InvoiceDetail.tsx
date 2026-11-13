import { ApiError, type AnchorJson, type ApiClient, type InclusionJson } from "@kyrbeis/console-kit";
import { smallestCovering } from "../lib/covering.js";
import { toInvoiceView } from "../lib/translate.js";
import { RevisionBlock } from "./RevisionBlock.js";
import { EmptyView, ErrorView } from "./States.js";

const wrap = { minWidth: 0, overflowWrap: "anywhere" } as const;

async function anchorOrUndefined(p: Promise<AnchorJson>): Promise<AnchorJson | undefined> {
  try {
    return await p;
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_anchor") return undefined;
    throw e;
  }
}

/** CA view: 4 GETs (history, digests, newest proof, anchor), older proofs on click. */
export async function InvoiceDetail(props: { client: ApiClient; ledgerId: string; id: string }) {
  const { client, ledgerId, id } = props;
  try {
    const history = await client.history(ledgerId, "invoices", id);
    const digests = await client.digests(ledgerId);
    const view = toInvoiceView(history);
    const newestRev = history[history.length - 1]!;
    const digest = smallestCovering(digests, newestRev);
    let proof: InclusionJson | undefined;
    let anchor: AnchorJson | undefined;
    if (digest !== null) {
      [proof, anchor] = await Promise.all([
        client.inclusionProof(ledgerId, newestRev.seq, digest.id),
        anchorOrUndefined(client.anchor(ledgerId, digest.id)),
      ]);
    }
    return (
      <div style={wrap}>
        <h2 style={wrap}>
          {view.number} <span className="status">{view.status}</span>
        </h2>
        <p>
          <a href={`/api/bundle/${encodeURIComponent(id)}`}>Download bundle</a>
        </p>
        <ol style={{ listStyle: "none", margin: 0, padding: 0, minWidth: 0 }}>
          {view.revisions.map((rv, i) => (
            <RevisionBlock
              key={rv.seq}
              view={rv}
              previous={view.revisions[i - 1]}
              revision={history[i]!}
              digest={digest}
              newest={i === view.revisions.length - 1 ? { proof, anchor } : undefined}
            />
          ))}
        </ol>
      </div>
    );
  } catch (e) {
    if (e instanceof ApiError) {
      if (e.code === "unknown_document") return <EmptyView message="No such invoice." />;
      return <ErrorView error={e} />;
    }
    throw e;
  }
}
