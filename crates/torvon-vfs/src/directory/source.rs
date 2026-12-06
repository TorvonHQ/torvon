//! The port the detectors read files through.

use std::path::PathBuf;

use super::skip_counters::{SkipCounters, SkipReason};
use super::skipped_entries::SkippedEntry;

/// One file offered for analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Path relative to the scan root, `/` separated on every platform.
    pub path: String,
    /// Size in bytes when the file was listed.
    pub size: u64,
    pub(crate) absolute: PathBuf,
}

/// Enumerates and reads the files of one source. Read-only.
pub trait FileSource: Sync {
    /// Files to analyze, in a deterministic order.
    fn files(&self) -> &[SourceFile];

    /// Bounded content of a file offered by [`FileSource::files`]. On failure the file
    /// is counted as skipped and the reason is returned.
    fn read(&self, file: &SourceFile) -> Result<Vec<u8>, SkipReason>;

    /// Skips counted so far.
    fn skipped(&self) -> SkipCounters;

    /// The skipped entries that were named by path, sorted by path then reason.
    /// A source that names none returns an empty list.
    fn skipped_entries(&self) -> Vec<SkippedEntry> {
        Vec::new()
    }
}
