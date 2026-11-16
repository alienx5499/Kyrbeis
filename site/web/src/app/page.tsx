import { AppCard } from "../components/AppCard.js";
import { ArtImage } from "../components/ArtImage.js";
import { Hero } from "../components/Hero.js";
import { HowItWorks } from "../components/HowItWorks.js";
import { appUrls } from "../lib/appUrls.js";

/** Composition root of the Site home (D13.2 to D13.6). */
export default function Home() {
  const { agentWitness, invoiceTrail } = appUrls();
  return (
    <div className="kk-home">
      <Hero dbaHref={agentWitness === null ? null : `${agentWitness}/dba`} />
      <section id="apps" className="kk-section">
        <h2>Two apps on one skeleton</h2>
        <div className="kk-cards">
          <AppCard
            title="Agent Witness"
            line="A provable record of every tool call a Kiro agent makes."
            image={<ArtImage name="agent-witness" sizes="(min-width: 900px) 480px, 100vw" />}
            caption="Every tool call, written down."
            url={agentWitness}
          />
          <AppCard
            title="Invoice Trail"
            line="A provable edit history of GST invoices, cancelled and never deleted."
            image={<ArtImage name="invoice-trail" sizes="(min-width: 900px) 480px, 100vw" />}
            caption="Edits and cancellations, kept."
            url={invoiceTrail}
          />
        </div>
      </section>
      <HowItWorks />
    </div>
  );
}
