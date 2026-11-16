"use client";
import { EmptyView, ErrorView, FIXED_ERROR, LoadingView } from "@kyrbeis/console-kit";
import type { HomeData } from "../../lib/home.js";
import { ActionList } from "./ActionList.js";
import { Hero } from "./Hero.js";
import { ProofSection } from "./ProofSection.js";
import { SessionChips } from "./SessionChips.js";
import { TamperTeaser } from "./TamperTeaser.js";
import { useHome } from "./useHome.js";

/** The whole Home page: hero, the record, the proof of the selected action, the tamper teaser (D8). */
export function HomeView({ data }: { data: HomeData }) {
  const h = useHome(data);
  const index = h.actions.findIndex((a) => a.id === h.selectedActionId);
  const empty = h.chips.length === 0;
  return (
    <div className="kk-home">
      <Hero stats={data.stats} />
      <section className="kk-section" id="record" aria-labelledby="record-title">
        <h2 id="record-title">The record</h2>
        {empty ? (
          <EmptyView message="No sessions have been recorded yet." />
        ) : (
          <>
            <SessionChips
              chips={h.chips}
              selectedId={h.selectedId}
              hasOlder={h.olderIds.length > 0}
              onSelect={h.selectSession}
              onOlder={h.showOlder}
            />
            <ActionList
              sessionId={h.selectedId}
              actions={h.actions}
              selectedActionId={h.selectedActionId}
              hasMore={h.nextOffset !== null}
              onSelect={h.selectAction}
              onMore={h.showMore}
            />
            {h.busy ? <LoadingView /> : null}
            {h.error ? <ErrorView error={FIXED_ERROR} /> : null}
          </>
        )}
      </section>
      {empty ? null : <ProofSection detail={h.detail} number={index < 0 ? null : index + 1} />}
      <TamperTeaser />
    </div>
  );
}
