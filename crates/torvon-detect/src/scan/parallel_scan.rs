//! Searches the files of a source on all cores. Each task reads one file, analyzes it and
//! drops its text, so the source held at any moment is bounded by the number of workers times
//! the file size limit, whatever the size of the tree.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use torvon_rules::Language;

use rayon::prelude::*;
use torvon_vfs::{FileSource, SourceFile};

use crate::analysis::{context_of, AnalyzedFile, FileOutcome, ReadManifest};
use crate::detector::{ScanError, ScanOptions};
use crate::engine::LanguageEngine;
use crate::language::{PathKind, SourceLanguage};
use crate::manifest::{LibraryCatalogue, ManifestFormat, ManifestReading};

use super::progress::ScanProgress;

/// The compiled engines of a detector, one per language prepared.
#[derive(Debug, Default)]
pub struct Engines {
    prepared: Vec<LanguageEngine>,
    libraries: LibraryCatalogue,
    /// Every grammar that has rules, prepared or not: what a run says it searches.
    searchable: Vec<SourceLanguage>,
}

impl Engines {
    /// Wraps the engines, the known libraries and the grammars that have rules.
    #[must_use]
    pub fn new(
        engines: Vec<LanguageEngine>,
        libraries: LibraryCatalogue,
        searchable: Vec<SourceLanguage>,
    ) -> Self {
        Self {
            prepared: engines,
            libraries,
            searchable,
        }
    }

    /// The engine for `language`, when it was prepared and has rules.
    #[must_use]
    pub fn engine(&self, language: SourceLanguage) -> Option<&LanguageEngine> {
        self.prepared
            .iter()
            .find(|engine| engine.language == language)
    }

    /// The languages a run with `options` searches: those with rules, limited to the selected
    /// ones, in catalogue order.
    #[must_use]
    pub fn searched(&self, options: &ScanOptions) -> Vec<String> {
        Language::ALL
            .iter()
            .filter(|language| {
                self.searchable.iter().any(|grammar| {
                    grammar.rules_language() == **language && options.includes(*grammar)
                })
            })
            .map(|language| language.as_str().to_string())
            .collect()
    }
}

/// One outcome per file, in the order the source lists them. Each file done is reported to
/// `progress`; workers race, so a sink keeps the highest count.
pub fn analyze_all(
    engines: &Engines,
    source: &dyn FileSource,
    options: &ScanOptions,
    progress: &dyn ScanProgress,
) -> Result<Vec<FileOutcome>, ScanError> {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(options.threads.unwrap_or(0))
        .build()
        .map_err(|_| ScanError::Threads)?;
    let files = source.files();
    let total = files.len();
    let done = AtomicUsize::new(0);
    let outcomes = pool.install(|| {
        files
            .par_iter()
            .map(|file| {
                let outcome = analyze_one(engines, source, file, options);
                let finished = done.fetch_add(1, Ordering::Relaxed) + 1;
                progress.files_analyzed(finished, total);
                outcome
            })
            .collect()
    });
    Ok(outcomes)
}

fn analyze_one(
    engines: &Engines,
    source: &dyn FileSource,
    file: &SourceFile,
    options: &ScanOptions,
) -> FileOutcome {
    if let Some(format) = ManifestFormat::of_path(&file.path) {
        return read_manifest(format, engines, source, file, options);
    }
    let named = SourceLanguage::grammar_of_name(&file.path);
    if !named.is_some_and(|language| options.includes(language)) {
        return FileOutcome::NotSource;
    }
    let language = match SourceLanguage::classify(&file.path) {
        PathKind::Source(language) => language,
        PathKind::Declaration => return FileOutcome::DeclarationFile,
        PathKind::Other => return FileOutcome::NotSource,
    };
    let Some(engine) = engines.engine(language) else {
        return FileOutcome::NotSource;
    };
    let started = Instant::now();
    let Ok(bytes) = source.read(file) else {
        return FileOutcome::Unreadable;
    };
    let analysis = engine.analyze(&file.path, &bytes, &options.limits);
    drop(bytes);
    FileOutcome::Analyzed(AnalyzedFile {
        path: file.path.clone(),
        language,
        context: context_of(&file.path),
        analysis,
        elapsed: started.elapsed(),
    })
}

/// A manifest is read only when `--lang` selects it and some library of its type is known.
fn read_manifest(
    format: ManifestFormat,
    engines: &Engines,
    source: &dyn FileSource,
    file: &SourceFile,
    options: &ScanOptions,
) -> FileOutcome {
    let wanted = format.selected_by(&options.languages);
    if !wanted || !engines.libraries.knows(format.package_type()) {
        return FileOutcome::NotSource;
    }
    let Ok(bytes) = source.read(file) else {
        return FileOutcome::Unreadable;
    };
    let reading = ManifestReading::of(format, &bytes, &engines.libraries, &options.limits);
    FileOutcome::Manifest(ReadManifest {
        path: file.path.clone(),
        context: context_of(&file.path),
        reading,
    })
}
