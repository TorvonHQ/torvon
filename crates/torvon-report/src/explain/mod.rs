//! The lines of `--verbose`: how a scan reached its result. For a person, not a contract.

pub mod endpoint;
pub mod repo;

use std::time::Duration;

/// The times of the stages of one scan.
#[derive(Debug, Clone, Copy, Default)]
pub struct Times {
    /// Walking the tree.
    pub walk: Duration,
    /// Preparing the rules.
    pub prepare: Duration,
    /// Reading and analyzing the files.
    pub read: Duration,
    /// The whole scan.
    pub total: Duration,
}

/// `0.3s`.
fn seconds(time: Duration) -> String {
    format!("{:.1}s", time.as_secs_f64())
}
