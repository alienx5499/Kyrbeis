const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** An ISO time as "1 Jan 2026, 10:00 UTC". Always UTC, so server and browser agree. */
export function formatTimestamp(iso: string): string {
  const d = new Date(iso);
  const month = MONTHS[d.getUTCMonth()];
  if (Number.isNaN(d.getTime()) || month === undefined) return iso;
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getUTCDate()} ${month} ${d.getUTCFullYear()}, ${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())} UTC`;
}

/** A readable time with the exact ISO value kept in `dateTime`. */
export function Timestamp({ iso, className }: { iso: string; className?: string }) {
  return (
    <time className={className} dateTime={iso}>
      {formatTimestamp(iso)}
    </time>
  );
}
