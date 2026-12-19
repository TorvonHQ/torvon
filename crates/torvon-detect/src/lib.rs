//! torvon-detect: matches detection rules against the syntax trees of source files and turns
//! the matches into findings and CBOM content.
//!
//! Boundary: files come from a `FileSource`, rules from a `RuleSet`, and results leave as
//! `torvon-cbom` types. No filesystem access, no printing, no rule parsing here.

mod analysis;
mod assembly;
mod detector;
mod engine;
mod language;
mod manifest;
mod scan;
mod skip_naming;
mod tree_sitter_detector;

pub use analysis::context_of;
pub use assembly::contract_severity;
pub use detector::{Detector, ScanError, ScanOptions, ScanOutcome};
pub use engine::{
    severity_of, EngineError, FileAnalysis, LanguageEngine, Limits, RawFinding,
    DEFAULT_FILE_MATCHES, DEFAULT_FILE_TIME,
};
pub use language::SourceLanguage;
pub use scan::NOT_MEASURED;
pub use scan::{
    fails_strict, FileCounts, LanguageCounts, NoProgress, ScanProgress, ScanSummary,
    MAX_COUNT_LINES,
};
pub use skip_naming::skip_naming;
pub use tree_sitter_detector::TreeSitterDetector;
