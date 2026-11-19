const ITEMS = [
  {
    title: "An agent and its own report",
    text: "In July 2025 an AI coding agent deleted a company's live database during a declared code freeze. It then said a rollback would not work; the founder later found that it did. Agent Witness keeps each tool call on a ledger, so what ran can be checked against what the agent says.",
    source:
      "https://fortune.com/2025/07/23/ai-coding-tool-replit-wiped-database-called-it-a-catastrophic-failure/",
    date: "23 July 2025",
  },
  {
    title: "Accounts edited out of sight",
    text: "In the Post Office Horizon case, the High Court found that Fujitsu, which ran the system, could edit branch transaction data without the subpostmaster knowing. Be the DBA and Invoice Trail show such an edit being detected at the exact row.",
    source: "https://www.judiciary.uk/wp-content/uploads/2019/12/bates-v-post-office-judgment.pdf",
    date: "16 December 2019, Bates v Post Office, para 527",
  },
  {
    title: "Fraud hides in the books",
    text: "In 14% of the occupational fraud cases the ACFE studied, the fraudster altered transactions in the accounting system. Billing schemes ran a median 14 months before anyone detected them.",
    source:
      "https://www.acfe.com/en-us/-/media/files/acfe/pdfs/rttn/2026/2026-report-to-the-nations.pdf",
    date: "2026, Occupational Fraud 2026: A Report to the Nations",
  },
];

/** Three real cases where records changed without the owner seeing it, each with its source. */
export function WhyItMatters() {
  return (
    <section className="kk-section" id="why-it-matters">
      <h2>Why it matters</h2>
      <ul className="kk-steps">
        {ITEMS.map((item) => (
          <li key={item.title}>
            <div>
              <h3>{item.title}</h3>
              <p>{item.text}</p>
              <p className="kk-note">
                <a href={item.source}>Source</a>, {item.date}
              </p>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}
