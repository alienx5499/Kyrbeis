use kyrbeis_ledger::AppError;

/// The one place sqlx errors become `AppError::Store`. The sqlx error is
/// dropped on purpose: it can carry SQL text or connection details.
pub(crate) fn store_err(_: sqlx::Error) -> AppError {
    AppError::Store("database error".into())
}
