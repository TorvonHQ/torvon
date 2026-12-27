//! Many files at once: the parallel run, the counts, and the exit-code policy.
//!
//! Boundary: a source and engines in, outcomes and a summary out. No rules are read here.

mod detail;
mod language_counts;
mod not_measured;
mod parallel_scan;
mod progress;
mod scan_summary;
mod tally;

pub use detail::{PreparedRules, ScanDetail};
pub use language_counts::{FileCounts, LanguageCounts};
pub use not_measured::{LIMIT_INDIRECTION, LIMIT_KEY_FILES, LIMIT_LANGUAGES, NOT_MEASURED};
pub use parallel_scan::{analyze_all, Engines};
pub use progress::{NoProgress, ScanProgress};
pub use scan_summary::{fails_strict, ScanSummary};
pub use tally::tally;
