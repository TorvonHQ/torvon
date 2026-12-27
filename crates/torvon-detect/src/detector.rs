//! The port the command line uses to scan: files in, CBOM content and a summary out.

use std::fmt;

use torvon_cbom::{CbomContent, ContractError};
use torvon_rules::Language;
use torvon_vfs::FileSource;

use crate::engine::Limits;
use crate::language::SourceLanguage;
use crate::scan::{NoProgress, PreparedRules, ScanDetail, ScanProgress, ScanSummary};

/// How a scan runs.
#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    /// Languages to search; empty means every language this build supports.
    pub languages: Vec<Language>,
    /// Time and match limits for each file.
    pub limits: Limits,
    /// Worker threads; `None` means one per available core. The result does not depend on it.
    pub threads: Option<usize>,
}

impl ScanOptions {
    /// True when files of `language` are to be searched.
    #[must_use]
    pub fn includes(&self, language: SourceLanguage) -> bool {
        self.languages.is_empty() || self.languages.contains(&language.rules_language())
    }
}

/// The result of one scan.
#[derive(Debug)]
pub struct ScanOutcome {
    /// Assets, findings and coverage, ready for the CBOM writer.
    pub content: CbomContent,
    /// Counts, and the policy that turns them into an exit code.
    pub summary: ScanSummary,
    /// What is kept about the files beside the counts.
    pub detail: ScanDetail,
    /// The rules it was prepared with.
    pub rules: PreparedRules,
}

/// Why a scan could not be completed. Names the cause only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// The worker threads could not be started.
    Threads,
    /// The findings broke a rule of the CBOM contract; a defect in a rule file or the tool.
    Contract(ContractError),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Threads => f.write_str("the worker threads could not be started"),
            Self::Contract(error) => write!(f, "the findings could not be written: {error}"),
        }
    }
}

impl std::error::Error for ScanError {}

impl From<ContractError> for ScanError {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}

/// Scans the files of a source.
pub trait Detector: Sync {
    /// Searches every file the source offers and returns what was found, reporting the
    /// analysis stage to `progress`.
    fn scan_with_progress(
        &self,
        source: &dyn FileSource,
        options: &ScanOptions,
        progress: &dyn ScanProgress,
    ) -> Result<ScanOutcome, ScanError>;

    /// Searches every file the source offers and returns what was found, reporting nothing.
    fn scan(
        &self,
        source: &dyn FileSource,
        options: &ScanOptions,
    ) -> Result<ScanOutcome, ScanError> {
        self.scan_with_progress(source, options, &NoProgress)
    }
}

#[cfg(test)]
mod tests {
    use super::ScanOptions;
    use crate::language::SourceLanguage;
    use torvon_rules::Language;

    #[test]
    fn no_languages_means_all_and_a_list_restricts() {
        let all = ScanOptions::default();
        assert!(all.includes(SourceLanguage::Java) && all.includes(SourceLanguage::Go));
        let go = ScanOptions {
            languages: vec![Language::Go],
            ..ScanOptions::default()
        };
        assert!(go.includes(SourceLanguage::Go));
        assert!(!go.includes(SourceLanguage::Java));
    }

    #[test]
    fn a_rule_language_selects_every_grammar_that_serves_it() {
        let ts = ScanOptions {
            languages: vec![Language::Ts],
            ..ScanOptions::default()
        };
        assert!(ts.includes(SourceLanguage::Ts) && ts.includes(SourceLanguage::Tsx));
        assert!(!ts.includes(SourceLanguage::Js) && !ts.includes(SourceLanguage::Java));
        let js = ScanOptions {
            languages: vec![Language::Js],
            ..ScanOptions::default()
        };
        assert!(js.includes(SourceLanguage::Js) && !js.includes(SourceLanguage::Ts));
    }
}
