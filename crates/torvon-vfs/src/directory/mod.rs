//! Directory source: enumerate and read the files of one directory, read-only.
//!
//! Boundary: a path and limits in, a sorted list of files and bounded bytes out.
//! No parsing, no printing, no detection. Every problem after the root check is a
//! counted skip, never an error.

mod binary_check;
mod directory_source;
mod exclude_set;
mod name_pattern;
mod order;
mod skip_counters;
mod skipped_entries;
mod source;
mod source_error;
mod walk_options;
mod walker;

pub use directory_source::DirectorySource;
pub use exclude_set::ExcludeSet;
pub use name_pattern::NamePattern;
pub use skip_counters::{SkipCounters, SkipReason};
pub use skipped_entries::{SkipNaming, SkippedEntry};
pub use source::{FileSource, SourceFile};
pub use source_error::SourceError;
pub use walk_options::WalkLimits;
