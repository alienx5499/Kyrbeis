import type { ApiError } from "../api.js";

export function EmptyView({ message }: { message: string }) {
  return (
    <div className="card muted" role="status">
      {message}
    </div>
  );
}

export function LoadingView({ label = "Loading" }: { label?: string }) {
  return (
    <div className="card muted" role="status">
      <span className="spinner" aria-hidden="true" /> {label}
    </div>
  );
}

/** Shows the error code and message only, as text. */
export function ErrorView({ error }: { error: ApiError }) {
  return (
    <div className="card alarm" role="alert">
      <p className="status status-failed">{error.code}</p>
      <p>{error.message}</p>
    </div>
  );
}
