//! The anchoring worker. `tick` runs the steps in order; the upgrade step
//! runs from `upgrade.rs`.
use super::config::WorkerConfig;
use super::error::AnchoringError;
use super::intake;
use super::ports::{AnchorOutbox, AnchorStore, BitcoinHeaders};
use super::report::TickReport;
use super::submit;
use super::upgrade;
use kyrbeis_ledger::Clock;
use kyrbeis_ots::calendar::Calendar;

pub struct AnchorWorker<S, O, C, H, K> {
    pub(crate) store: S,
    pub(crate) outbox: O,
    pub(crate) calendar: C,
    pub(crate) headers: H,
    pub(crate) clock: K,
    pub(crate) config: WorkerConfig,
}

impl<S, O, C, H, K> AnchorWorker<S, O, C, H, K>
where
    S: AnchorStore,
    O: AnchorOutbox,
    C: Calendar,
    H: BitcoinHeaders,
    K: Clock,
{
    pub fn new(
        store: S,
        outbox: O,
        calendar: C,
        headers: H,
        clock: K,
        config: WorkerConfig,
    ) -> Self {
        Self {
            store,
            outbox,
            calendar,
            headers,
            clock,
            config,
        }
    }

    /// One pass: intake, submit, then upgrade and fail.
    pub async fn tick(&self) -> Result<TickReport, AnchoringError> {
        let mut report = TickReport::default();
        let works = intake::run(
            &self.store,
            &self.outbox,
            &self.clock,
            &self.config,
            &mut report,
        )
        .await?;
        submit::run(
            &self.store,
            &self.outbox,
            &self.calendar,
            &self.clock,
            &self.config,
            works,
            &mut report,
        )
        .await?;
        upgrade::run(
            &self.store,
            &self.calendar,
            &self.headers,
            &self.clock,
            &self.config,
            &mut report,
        )
        .await?;
        Ok(report)
    }
}
