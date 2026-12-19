//! The one place the tool writes: a named file in the output directory.
//!
//! Boundary: create the directory, write or remove one file from a fixed list, nothing else.
//! The file is written under a temporary name and renamed, so a failed run never leaves
//! a half-written output behind.

use std::fmt;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The files the tool may write. A name cannot be built from text, so a path separator
/// or `..` can never reach the filesystem through this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFile {
    /// The CBOM, `torvon.cbom.json`.
    CbomJson,
    /// The findings document, `torvon.findings.json`.
    FindingsJson,
    /// The HTML report, `torvon-report.html`.
    ReportHtml,
    /// The SARIF log, `torvon.sarif`.
    Sarif,
    /// The text report of an endpoint scan, `torvon-report.txt`.
    ReportText,
}

impl OutputFile {
    /// Every file, in a fixed order.
    pub const ALL: [OutputFile; 5] = [
        OutputFile::CbomJson,
        OutputFile::FindingsJson,
        OutputFile::ReportHtml,
        OutputFile::Sarif,
        OutputFile::ReportText,
    ];

    /// The fixed file name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CbomJson => "torvon.cbom.json",
            Self::FindingsJson => "torvon.findings.json",
            Self::ReportHtml => "torvon-report.html",
            Self::Sarif => "torvon.sarif",
            Self::ReportText => "torvon-report.txt",
        }
    }
}

/// Why the output directory could not be prepared or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputError {
    /// The path exists and is not a directory.
    NotADirectory,
    /// The directory (or one of its parents) could not be created.
    CannotCreate,
    /// The file could not be written.
    CannotWrite,
    /// An earlier file of that name could not be removed.
    CannotRemove,
}

impl fmt::Display for OutputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotADirectory => "the output path exists and is not a directory",
            Self::CannotCreate => "the output directory could not be created",
            Self::CannotWrite => "the output file could not be written",
            Self::CannotRemove => "an earlier output file could not be removed",
        })
    }
}

impl std::error::Error for OutputError {}

/// A directory the tool writes its outputs into.
#[derive(Debug)]
pub struct OutputDirectory {
    path: PathBuf,
}

impl OutputDirectory {
    /// Uses `path` as the output directory, creating it and its parents if missing.
    pub fn create(path: &Path) -> Result<Self, OutputError> {
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(OutputError::NotADirectory),
            Err(_) => fs::create_dir_all(path).map_err(|_| OutputError::CannotCreate)?,
        }
        Ok(Self {
            path: path.to_path_buf(),
        })
    }

    /// Writes `bytes` as `file`, replacing a file of that name.
    pub fn write(&self, file: OutputFile, bytes: &[u8]) -> Result<(), OutputError> {
        let target = self.path.join(file.name());
        let temporary = self.path.join(format!(".{}.tmp", file.name()));
        let written = write_new(&temporary, bytes)
            .and_then(|()| fs::rename(&temporary, &target).map_err(|_| OutputError::CannotWrite));
        if written.is_err() {
            // Best effort: the temporary file must not outlive a failed write.
            let _ = fs::remove_file(&temporary);
        }
        written
    }

    /// Removes `file` if it is there. A link is removed and its target is left alone; a
    /// directory under the name is refused and left untouched; a missing file is fine.
    pub fn remove(&self, file: OutputFile) -> Result<(), OutputError> {
        let target = self.path.join(file.name());
        match fs::symlink_metadata(&target) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(OutputError::CannotRemove),
            Ok(metadata) if metadata.is_dir() => Err(OutputError::CannotRemove),
            Ok(_) => fs::remove_file(&target).map_err(|_| OutputError::CannotRemove),
        }
    }
}

/// Writes a file that must not exist yet. A stale file or link under the name is removed
/// first (removing a link never touches its target), so a write never follows a link.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), OutputError> {
    let _ = fs::remove_file(path);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| OutputError::CannotWrite)?;
    file.write_all(bytes).map_err(|_| OutputError::CannotWrite)
}
