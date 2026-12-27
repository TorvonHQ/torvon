//! The detector that matches rules against tree-sitter syntax trees. It only composes: the
//! engine finds, the scan counts, the assembly builds the CBOM content.

use torvon_rules::{NameCatalogue, Rule, RuleSet};
use torvon_vfs::FileSource;

use crate::assembly::assemble;
use crate::detector::{Detector, ScanError, ScanOptions, ScanOutcome};
use crate::engine::{EngineError, FileAnalysis, LanguageEngine, Limits};
use crate::language::SourceLanguage;
use crate::manifest::LibraryCatalogue;
use crate::scan::{analyze_all, tally, Engines, ScanProgress};

/// A detector with the rules of a set compiled for every language this build can parse.
#[derive(Debug)]
pub struct TreeSitterDetector {
    engines: Engines,
    names: NameCatalogue,
}

impl TreeSitterDetector {
    /// Compiles `rules`. A rule that cannot run is refused here, by id, before any file is read.
    pub fn new(rules: &dyn RuleSet) -> Result<Self, EngineError> {
        let mut engines = Vec::new();
        for language in SourceLanguage::ALL {
            let chosen: Vec<&Rule> = rules
                .rules()
                .iter()
                .filter(|rule| language.takes(rule))
                .collect();
            if !chosen.is_empty() {
                let engine = LanguageEngine::new(language, &chosen)?;
                engines.push(engine.with_declarations(rules.declarations(), rules.tls_policies())?);
            }
        }
        Ok(Self {
            engines: Engines::new(engines, LibraryCatalogue::new(rules.libraries())),
            names: rules.names().clone(),
        })
    }

    /// Analyzes bytes already in memory as the file at `path`. `None` when the path is not a
    /// language with rules in this detector.
    #[must_use]
    pub fn analyze_bytes(&self, path: &str, bytes: &[u8], limits: &Limits) -> Option<FileAnalysis> {
        let language = SourceLanguage::from_path(path)?;
        self.engines
            .engine(language)
            .map(|engine| engine.analyze(path, bytes, limits))
    }
}

impl Detector for TreeSitterDetector {
    fn scan_with_progress(
        &self,
        source: &dyn FileSource,
        options: &ScanOptions,
        progress: &dyn ScanProgress,
    ) -> Result<ScanOutcome, ScanError> {
        let outcomes = analyze_all(&self.engines, source, options, progress)?;
        let totals = tally(outcomes, source, options);
        let mut coverage = totals.coverage();
        coverage.searched_languages = self.engines.searched(options);
        let content = assemble(&totals.files, &totals.manifests, coverage, &self.names)?;
        Ok(ScanOutcome {
            content,
            summary: totals.summary,
        })
    }
}
