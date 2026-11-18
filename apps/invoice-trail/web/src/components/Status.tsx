export function Status({ status }: { status: string }) {
  if (status === "cancelled") return <span className="kk-struck">cancelled</span>;
  if (status === "edited") return <span className="kk-note">edited</span>;
  return <span>{status}</span>;
}
