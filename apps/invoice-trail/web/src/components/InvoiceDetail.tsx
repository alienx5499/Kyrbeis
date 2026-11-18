import { Button, Card, EmptyView, ErrorView } from "@kyrbeis/console-kit";
import { withBase } from "../lib/basePath.js";
import type { InvoiceDetailResult } from "../lib/invoiceDetail.js";
import { HeadCheckNote } from "./HeadCheckNote.js";
import { RevisionBlock } from "./RevisionBlock.js";

/** CA view: renders loaded data only. It makes no requests (see lib/invoiceDetail.ts). */
export function InvoiceDetail(props: { detail: InvoiceDetailResult }) {
  const { detail } = props;
  if ("error" in detail) {
    if (detail.error.code === "unknown_document") return <EmptyView message="No such invoice." />;
    return <ErrorView error={detail.error} />;
  }
  const { id, view, history, digest, proof, anchor, head } = detail;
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
}
