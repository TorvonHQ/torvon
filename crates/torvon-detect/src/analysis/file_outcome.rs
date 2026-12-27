//! What became of one file offered by the source.

use std::time::Duration;

use torvon_cbom::Context;

use crate::engine::FileAnalysis;
use crate::language::SourceLanguage;
use crate::manifest::ManifestReading;

/// A file that was read and searched.
#[derive(Debug)]
pub struct AnalyzedFile {
    /// Path relative to the scan root.
    pub path: String,
    /// The language it was searched as.
    pub language: SourceLanguage,
    /// Production or test code, by path.
    pub context: Context,
    /// What the engine found in it.
    pub analysis: FileAnalysis,
    /// Time taken to read and analyze it.
    pub elapsed: Duration,
}

/// A dependency manifest that was read.
#[derive(Debug)]
pub struct ReadManifest {
    /// Path relative to the scan root.
    pub path: String,
    /// Production or test code, by path.
    pub context: Context,
    /// The known libraries it declares.
    pub reading: ManifestReading,
}

/// The outcome for one file, in the order the source listed it.
#[derive(Debug)]
pub enum FileOutcome {
    /// Not a language this build searches, or a language the run excluded. Never read.
    NotSource,
    /// A TypeScript declaration file of a searched language: types only, counted, never read.
    DeclarationFile,
    /// A supported file that could not be read; the source has already counted it.
    Unreadable,
    /// Read and searched, completely or up to a limit.
    Analyzed(AnalyzedFile),
    /// A dependency manifest, read for known libraries.
    Manifest(ReadManifest),
}
