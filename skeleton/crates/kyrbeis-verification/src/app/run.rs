//! The verification service: collect through read ports, then run the rules.
use kyrbeis_ledger::Clock;
use kyrbeis_ledger::domain::journal::LedgerId;

use super::collect::collect_inputs;
use super::error::VerifyError;
use super::ports::{AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead};
use crate::domain::{Report, VerifyConfig, VerifyDomainError, verify};

/// Verifies one ledger. A port failure returns no report (V-REP.4).
#[allow(clippy::too_many_arguments)]
pub async fn verify_ledger<J, D, A, M, H, K>(
    j: &J,
    d: &D,
    a: &A,
    m: &M,
    h: &H,
    k: &K,
    ledger: &LedgerId,
    cfg: &VerifyConfig,
) -> Result<Report, VerifyError>
where
    J: JournalRead,
    D: DigestRead,
    A: AnchorRead,
    M: MirrorRead,
    H: HeaderRead,
    K: Clock,
{
    let inputs = collect_inputs(j, d, a, m, h, k, ledger).await?;
    verify(&inputs, cfg).map_err(|e| match e {
        VerifyDomainError::BadClock => VerifyError::BadClock,
    })
}
