//! Why a verification run produced no report.
use kyrbeis_ledger::AppError;
use std::fmt;

/// `Port`: a port failed (a header failure is an incomplete check, not this).
/// `BadClock`: the clock text is not `YYYY-MM-DDTHH:MM:SSZ`, so no age can be judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    Port(AppError),
    BadClock,
}

impl From<AppError> for VerifyError {
    fn from(e: AppError) -> Self {
        VerifyError::Port(e)
    }
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VerifyError::Port(e) => write!(f, "verification read failed: {e}"),
            VerifyError::BadClock => f.write_str("verification clock is not a UTC timestamp"),
        }
    }
}

impl std::error::Error for VerifyError {}
