//! Many files at once: the parallel run, the counts, and the exit-code policy.
//!
//! Boundary: a source and engines in, outcomes and a summary out. No rules are read here.

mod language_counts;
mod not_measured;
mod parallel_scan;
mod progress;
mod progress_step;
mod scan_summary;
mod tally;

pub use language_counts::{FileCounts, LanguageCounts};
pub use not_measured::NOT_MEASURED;
pub use parallel_scan::{analyze_all, Engines};
pub use progress::{NoProgress, ScanProgress, MAX_COUNT_LINES};
pub use scan_summary::{fails_strict, ScanSummary};
pub use tally::tally;
