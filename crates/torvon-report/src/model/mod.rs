//! The findings model: what a scan found and covered, in the order every report lists it.
//!
//! Boundary: built once from a scan result and the rule set, read by every format. Holds
//! counts, relative paths and rule text only; never source text, and nothing is escaped here
//! (a format escapes what it writes).

mod coverage;
mod findings;
mod groups;
mod input;
mod libraries;
mod pqc;
mod report;
mod summary;

pub use coverage::{Coverage, LanguageCoverage};
pub use findings::{FindingView, MAX_LISTED_FINDINGS};
pub use groups::{Group, GroupLocation};
pub use input::ReportInput;
pub use libraries::LibraryView;
pub use pqc::{PqcSummary, PQC_LIMIT};
pub(crate) use report::above_informational;
pub use report::Report;
pub use summary::{SeverityCounts, Summary};
pub use torvon_detect::{LIMIT_INDIRECTION, LIMIT_KEY_FILES, LIMIT_LANGUAGES, NOT_MEASURED};
