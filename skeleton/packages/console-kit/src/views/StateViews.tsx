import type { ApiError } from "../api.js";

export function EmptyView({ message }: { message: string }) {
  return (
    <div className="kk-card kk-state" role="status">
      {message}
    </div>
  );
}

/** `delayed` is for route loading screens: they stay invisible for the loader delay, so fast pages never flash them. */
export function LoadingView({
  label = "Loading",
  delayed = false,
}: {
  label?: string;
  delayed?: boolean;
}) {
  return (
    <div
      className={delayed ? "kk-card kk-state kk-state-delayed" : "kk-card kk-state"}
      role="status"
    >
      <span className="spinner" aria-hidden="true" /> {label}
    </div>
  );
}

/** Shows the error code and message only, as text. */
export function ErrorView({ error }: { error: ApiError }) {
  return (
    <div className="kk-card kk-card-alarm kk-state" role="alert">
      <p className="status status-failed">{error.code}</p>
      <p>{error.message}</p>
    </div>
  );
}
