// Local copy of the console-kit state views: console-kit exports only "." and its index.ts
// does not re-export them, so the same markup and classes are rendered here. The stylesheet
// comes from console-kit ThemeScope.
import type { ApiError } from "@kyrbeis/console-kit";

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
