//! The detector that matches rules against tree-sitter syntax trees. It only composes: the
//! engine finds, the scan counts, the assembly builds the CBOM content.

use torvon_rules::{Language, NameCatalogue, Rule, RuleSet};
use torvon_vfs::FileSource;

use crate::assembly::assemble;
use crate::detector::{Detector, ScanError, ScanOptions, ScanOutcome};
use crate::engine::{EngineError, FileAnalysis, LanguageEngine, Limits};
use crate::language::SourceLanguage;
use crate::manifest::LibraryCatalogue;
use crate::scan::{analyze_all, tally, Engines, NoProgress, PreparedRules, ScanProgress};

/// A detector with the rules of a set compiled for the grammars it was prepared for.
#[derive(Debug)]
pub struct TreeSitterDetector {
    engines: Engines,
    names: NameCatalogue,
    prepared: PreparedRules,
}

impl TreeSitterDetector {
    /// Compiles `rules` for every grammar. A rule that cannot run is refused here, by id,
    /// before any file is read.
    pub fn new(rules: &dyn RuleSet) -> Result<Self, EngineError> {
        Self::prepare(rules, &SourceLanguage::ALL, &NoProgress)
    }

    /// Compiles only what the files of `source` that `options` select need. The scan of that
    /// source gives what [`Self::new`] would give.
    pub fn for_source(
        rules: &dyn RuleSet,
        source: &dyn FileSource,
        options: &ScanOptions,
        progress: &dyn ScanProgress,
    ) -> Result<Self, EngineError> {
        Self::prepare(rules, &grammars_present(source, options), progress)
    }

    fn prepare(
        rules: &dyn RuleSet,
        wanted: &[SourceLanguage],
        progress: &dyn ScanProgress,
    ) -> Result<Self, EngineError> {
        let has_rules =
            |grammar: &SourceLanguage| rules.rules().iter().any(|rule| grammar.takes(rule));
        let grammars: Vec<SourceLanguage> = wanted.iter().copied().filter(has_rules).collect();
        let languages: Vec<Language> = Language::ALL
            .iter()
            .copied()
            .filter(|language| grammars.iter().any(|g| g.rules_language() == *language))
            .collect();
        let mut engines = Vec::new();
        for (at, language) in languages.iter().enumerate() {
            progress.preparing_language(*language, at + 1, languages.len());
            for grammar in grammars.iter().filter(|g| g.rules_language() == *language) {
                engines.push(engine_of(rules, *grammar)?);
            }
        }
        let count = rules
            .rules()
            .iter()
            .filter(|rule| grammars.iter().any(|g| g.takes(rule)))
            .count();
        progress.rules_prepared(count, &languages);
        let searchable = SourceLanguage::ALL.into_iter().filter(has_rules).collect();
        let libraries = LibraryCatalogue::new(rules.libraries());
        Ok(Self {
            engines: Engines::new(engines, libraries, searchable),
            names: rules.names().clone(),
            prepared: PreparedRules { count, languages },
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
            detail: totals.detail,
            rules: self.prepared.clone(),
        })
    }
}

/// The grammar of each source file the run searches, without repeats.
fn grammars_present(source: &dyn FileSource, options: &ScanOptions) -> Vec<SourceLanguage> {
    let mut present: Vec<SourceLanguage> = source
        .files()
        .iter()
        .filter_map(|file| SourceLanguage::from_path(&file.path))
        .filter(|grammar| options.includes(*grammar))
        .collect();
    present.sort_unstable();
    present.dedup();
    present
}

fn engine_of(rules: &dyn RuleSet, grammar: SourceLanguage) -> Result<LanguageEngine, EngineError> {
    let chosen: Vec<&Rule> = rules
        .rules()
        .iter()
        .filter(|rule| grammar.takes(rule))
        .collect();
    LanguageEngine::new(grammar, &chosen)?
        .with_declarations(rules.declarations(), rules.tls_policies())
}
