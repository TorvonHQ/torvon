//! The directory implementation of [`FileSource`].

use std::fs;
use std::path::{Path, PathBuf};

use super::binary_check::is_binary;
use super::exclude_set::ExcludeSet;
use super::skip_counters::{SharedCounters, SkipCounters, SkipReason};
use super::skipped_entries::{SharedEntries, SkipNaming, SkippedEntry};
use super::source::{FileSource, SourceFile};
use super::source_error::SourceError;
use super::walk_options::WalkLimits;
use super::walker::{walk, Skips};
use crate::bounded_input::{read_file, InputError};

/// A directory walked once at `open`, read lazily afterwards. Read-only.
#[derive(Debug)]
pub struct DirectorySource {
    root: PathBuf,
    files: Vec<SourceFile>,
    limits: WalkLimits,
    counters: SharedCounters,
    entries: SharedEntries,
    naming: SkipNaming,
}

impl DirectorySource {
    /// Walks `root` and keeps the files to analyze. This is the only call that can fail
    /// the run; after it every problem is a counted skip.
    pub fn open(
        root: &Path,
        limits: WalkLimits,
        excludes: &ExcludeSet,
    ) -> Result<Self, SourceError> {
        Self::open_naming(root, limits, excludes, SkipNaming::none())
    }

    /// Like [`DirectorySource::open`], and also names the skipped entries `naming` asks for.
    pub fn open_naming(
        root: &Path,
        limits: WalkLimits,
        excludes: &ExcludeSet,
        naming: SkipNaming,
    ) -> Result<Self, SourceError> {
        let root = check_root(root)?;
        let counters = SharedCounters::default();
        let entries = SharedEntries::default();
        let files = walk(
            &root,
            &limits,
            excludes,
            &Skips::new(&counters, &entries, &naming),
        );
        Ok(Self {
            root,
            files,
            limits,
            counters,
            entries,
            naming,
        })
    }
}

fn check_root(root: &Path) -> Result<PathBuf, SourceError> {
    let metadata = fs::metadata(root).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => SourceError::NotFound,
        _ => SourceError::Unreadable,
    })?;
    if !metadata.is_dir() {
        return Err(SourceError::NotADirectory);
    }
    fs::read_dir(root).map_err(|_| SourceError::Unreadable)?;
    root.canonicalize().map_err(|_| SourceError::Unreadable)
}

impl DirectorySource {
    /// Re-checks at read time what the walk decided at listing time: the path is still a
    /// regular file, not a link, and still resolves inside the root. A path swapped for a
    /// link after the walk is refused. A swap between this check and the open is not
    /// closed without platform-specific open flags; the window is one system call wide.
    fn still_inside_root(&self, path: &Path) -> Result<(), SkipReason> {
        let metadata = fs::symlink_metadata(path).map_err(|_| SkipReason::Unreadable)?;
        if metadata.file_type().is_symlink() {
            return Err(SkipReason::Symlink);
        }
        if !metadata.is_file() {
            return Err(SkipReason::Unreadable);
        }
        match fs::canonicalize(path) {
            Ok(resolved) if resolved.starts_with(&self.root) => Ok(()),
            Ok(_) => Err(SkipReason::SymlinkOutsideRoot),
            Err(_) => Err(SkipReason::Unreadable),
        }
    }
}

impl FileSource for DirectorySource {
    fn files(&self) -> &[SourceFile] {
        &self.files
    }

    fn read(&self, file: &SourceFile) -> Result<Vec<u8>, SkipReason> {
        let limit = usize::try_from(self.limits.max_file_size).unwrap_or(usize::MAX);
        let content = self
            .still_inside_root(&file.absolute)
            .and_then(|()| {
                read_file(&file.absolute, limit).map_err(|error| match error {
                    InputError::TooLarge { .. } => SkipReason::TooLarge,
                    _ => SkipReason::Unreadable,
                })
            })
            .and_then(|bytes| {
                if is_binary(&bytes) {
                    Err(SkipReason::Binary)
                } else {
                    Ok(bytes)
                }
            });
        if let Err(reason) = content {
            self.counters.record(reason);
            if self.naming.names(&file.path, false) {
                self.entries.push(&file.path, reason);
            }
        }
        content
    }

    fn skipped(&self) -> SkipCounters {
        self.counters.snapshot()
    }

    fn skipped_entries(&self) -> Vec<SkippedEntry> {
        self.entries.sorted()
    }
}
