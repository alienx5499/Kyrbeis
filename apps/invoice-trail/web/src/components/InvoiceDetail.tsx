import {
  type AnchorJson,
  type ApiClient,
  ApiError,
  Button,
  Card,
  EmptyView,
  ErrorView,
  type InclusionJson,
} from "@kyrbeis/console-kit";
import { withBase } from "../lib/basePath.js";
import { smallestCovering } from "../lib/covering.js";
import { checkHead, type HeadCheck } from "../lib/head.js";
import { toInvoiceView } from "../lib/translate.js";
import { HeadCheckNote } from "./HeadCheckNote.js";
import { RevisionBlock } from "./RevisionBlock.js";

async function anchorOrUndefined(p: Promise<AnchorJson>): Promise<AnchorJson | undefined> {
  try {
    return await p;
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_anchor") return undefined;
    throw e;
  }
}

/** CA view: 5 GETs (history, digests, newest proof, anchor, head), older proofs on click. */
export async function InvoiceDetail(props: { client: ApiClient; ledgerId: string; id: string }) {
  const { client, ledgerId, id } = props;
  try {
    const history = await client.history(ledgerId, "invoices", id);
    const digests = await client.digests(ledgerId);
    const view = toInvoiceView(history);
    const newestRev = history[history.length - 1];
    if (newestRev === undefined) throw new Error("empty history");
    const digest = smallestCovering(digests, newestRev);
    let proof: InclusionJson | undefined;
    let anchor: AnchorJson | undefined;
    let head: HeadCheck = { state: "unchecked" };
    if (digest !== null) {
      [proof, anchor, head] = await Promise.all([
        client.inclusionProof(ledgerId, newestRev.seq, digest.id),
        anchorOrUndefined(client.anchor(ledgerId, digest.id)),
        checkHead(client, ledgerId, id, digests, newestRev),
      ]);
    }
    return (
      <div className="kk-wrap">
        <Card>
          <h2 className="kk-wrap">
            {view.number}{" "}
            {view.status === "cancelled" ? (
              <span className="kk-struck">cancelled</span>
            ) : view.status === "edited" ? (
              <span className="kk-note">edited</span>
            ) : (
              <span>{view.status}</span>
            )}
          </h2>
          <Button variant="secondary" href={withBase(`/api/bundle/${encodeURIComponent(id)}`)}>
            Download proof bundle
          </Button>
          <HeadCheckNote check={head} />
        </Card>
        <ol className="kk-inv-list">
          {view.revisions.map((rv, i) => {
            const revision = history[i];
            if (revision === undefined) throw new Error("revision missing for view");
            return (
              <RevisionBlock
                key={rv.seq}
                step={i + 1}
                view={rv}
                previous={view.revisions[i - 1]}
                revision={revision}
                digest={digest}
                anchor={anchor}
                newest={i === view.revisions.length - 1 ? { proof, anchor } : undefined}
              />
            );
          })}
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
