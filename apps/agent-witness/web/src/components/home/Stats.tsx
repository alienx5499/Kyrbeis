import type { HomeStats } from "../../lib/home.js";

/** Three real numbers from the API, in mono (D8.2). */
export function Stats({ stats }: { stats: HomeStats }) {
  const actionsLabel = stats.capped ? "actions in the newest 10 sessions" : "actions written down";
  const items: { value: string; label: string }[] = [
    { value: String(stats.actions), label: actionsLabel },
    { value: String(stats.sessions), label: "sessions" },
    {
      value: stats.lastBlock === null ? "none yet" : String(stats.lastBlock),
      label: "last Bitcoin block",
    },
  ];
  return (
    <dl className="kk-stats">
      {items.map((s) => (
        <div key={s.label} className="kk-stat">
          <dt className="kk-stat-label">{s.label}</dt>
          <dd className="mono kk-stat-value">{s.value}</dd>
        </div>
      ))}
    </dl>
  );
}
