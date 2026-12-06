//! Analysis of one file: the language, the context of its path, and the outcome.
//!
//! Boundary: one file's bytes in, one outcome out. No threads, no CBOM.

mod file_outcome;
mod test_path;

pub use file_outcome::{AnalyzedFile, FileOutcome, ReadManifest};
pub use test_path::context_of;
