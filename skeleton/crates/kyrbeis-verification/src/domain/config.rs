//! Settings for one verification run.

/// Default Window: 6 hours, in seconds.
const DEFAULT_WINDOW_SECS: u64 = 6 * 3600;

/// How a run judges digests. `window_secs` is the Window: a digest older than
/// this with no confirmed anchor is reported as missing its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyConfig {
    pub window_secs: u64,
}

impl Default for VerifyConfig {
    fn default() -> Self {
        VerifyConfig {
            window_secs: DEFAULT_WINDOW_SECS,
        }
    }
}
