//! torvon-vfs: the only crate that touches the filesystem and standard input.

pub mod bounded_input;
mod directory;
mod output_directory;

pub use bounded_input::{read_bounded, read_file, read_stdin, InputError};
pub use directory::{
    DirectorySource, ExcludeSet, FileSource, NamePattern, SkipCounters, SkipNaming, SkipReason,
    SkippedEntry, SourceError, SourceFile, WalkLimits,
};
pub use output_directory::{OutputDirectory, OutputError, OutputFile};
