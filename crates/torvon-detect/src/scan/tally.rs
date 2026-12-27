//! Adds up the outcomes of a scan: the analyzed files, the summary and the coverage.

use torvon_cbom::{Coverage, IncompleteEntry, IncompleteReason, Pqc};
use torvon_rules::Severity;
use torvon_vfs::{FileSource, SkipReason};

use super::{ScanDetail, ScanSummary, NOT_MEASURED};
use crate::analysis::{AnalyzedFile, FileOutcome, ReadManifest};
use crate::detector::ScanOptions;
use crate::engine::severity_of;
use crate::language::SourceLanguage;
use crate::manifest::ManifestFormat;

/// What the outcomes add up to.
pub struct Tally {
    /// The analyzed files, in listing order.
    pub files: Vec<AnalyzedFile>,
    /// The manifests read, in listing order.
    pub manifests: Vec<ReadManifest>,
    /// The counts.
    pub summary: ScanSummary,
    /// What is kept about the files beside the counts.
    pub detail: ScanDetail,
}

impl Tally {
    /// The coverage the CBOM records.
    #[must_use]
    pub fn coverage(&self) -> Coverage {
        Coverage {
            files_analyzed: self.summary.files_analyzed,
            files_with_parse_errors: self.summary.files_with_parse_errors,
            incomplete: self.summary.incomplete.clone(),
            incomplete_more: self.summary.incomplete_more,
            searched_languages: Vec::new(),
            not_measured: NOT_MEASURED.iter().map(ToString::to_string).collect(),
        }
    }
}

/// Adds up `outcomes`, together with the entries the source skipped before analysis.
#[must_use]
pub fn tally(outcomes: Vec<FileOutcome>, source: &dyn FileSource, options: &ScanOptions) -> Tally {
    let mut summary = ScanSummary::default();
    let mut files = Vec::new();
    let mut manifests = Vec::new();
    let mut incomplete = Vec::new();
    let mut detail = ScanDetail::default();
    for (listed, outcome) in source.files().iter().zip(outcomes) {
        detail.add(listed, &outcome);
        match outcome {
            FileOutcome::NotSource => summary.not_source = summary.not_source.saturating_add(1),
            FileOutcome::DeclarationFile => {
                summary.declaration_files = summary.declaration_files.saturating_add(1);
            }
            FileOutcome::Unreadable => {}
            FileOutcome::Analyzed(file) => {
                count_file(&file, &mut summary, &mut incomplete);
                files.push(file);
            }
            FileOutcome::Manifest(manifest) => {
                count_manifest(&manifest, &mut summary, &mut incomplete);
                manifests.push(manifest);
            }
        }
    }
    incomplete.extend(skipped_sources(source, options));
    summary.skipped = source.skipped();
    summary.set_incomplete(incomplete);
    Tally {
        files,
        manifests,
        summary,
        detail,
    }
}

fn count_file(
    file: &AnalyzedFile,
    summary: &mut ScanSummary,
    incomplete: &mut Vec<IncompleteEntry>,
) {
    count_read(file, summary);
    summary.rejected_captures += file.analysis.rejected;
    if let Some(reason) = file.analysis.stopped {
        incomplete.push(IncompleteEntry {
            file: file.path.clone(),
            reason,
        });
    }
    for finding in &file.analysis.findings {
        summary.count_finding(severity_of(finding));
        if finding.rule.pqc == Pqc::Vulnerable {
            summary.pqc_vulnerable = summary.pqc_vulnerable.saturating_add(1);
        }
    }
}

/// A manifest is counted apart from source files; each library is an informational finding.
fn count_manifest(
    manifest: &ReadManifest,
    summary: &mut ScanSummary,
    incomplete: &mut Vec<IncompleteEntry>,
) {
    summary.manifest_files = summary.manifest_files.saturating_add(1);
    if let Some(reason) = manifest.reading.stopped {
        incomplete.push(IncompleteEntry {
            file: manifest.path.clone(),
            reason,
        });
    }
    for _ in &manifest.reading.libraries {
        summary.count_finding(Severity::Info);
    }
}

/// Counts a read file as code or as configuration; configuration never touches the code counts.
fn count_read(file: &AnalyzedFile, summary: &mut ScanSummary) {
    let errors = file.analysis.parse_errors;
    if file.language.config_grammar().is_some() {
        summary.config_files = summary.config_files.saturating_add(1);
        if errors {
            summary.config_parse_errors = summary.config_parse_errors.saturating_add(1);
        }
        return;
    }
    summary.files_analyzed = summary.files_analyzed.saturating_add(1);
    summary
        .by_language
        .record(file.language.rules_language(), errors);
    if errors {
        summary.files_with_parse_errors = summary.files_with_parse_errors.saturating_add(1);
    }
}

/// The entries the source named as skipped, minus the sources of a language the run excluded.
fn skipped_sources(source: &dyn FileSource, options: &ScanOptions) -> Vec<IncompleteEntry> {
    source
        .skipped_entries()
        .into_iter()
        .filter(|entry| is_selected(&entry.path, options))
        .map(|entry| IncompleteEntry {
            file: entry.path,
            reason: reason_of(entry.reason),
        })
        .collect()
}

/// False for a file that `--lang` excludes, and for a manifest of an installed package, which is
/// never read.
fn is_selected(path: &str, options: &ScanOptions) -> bool {
    if ManifestFormat::is_installed_package_manifest(path) {
        return false;
    }
    if let Some(format) = ManifestFormat::of_path(path) {
        return format.selected_by(&options.languages);
    }
    SourceLanguage::grammar_of_name(path).is_none_or(|language| options.includes(language))
}

pub(super) const fn reason_of(reason: SkipReason) -> IncompleteReason {
    match reason {
        SkipReason::TooLarge => IncompleteReason::TooLarge,
        SkipReason::TooDeep => IncompleteReason::TooDeep,
        SkipReason::SymlinkOutsideRoot => IncompleteReason::SymlinkOutsideRoot,
        SkipReason::Symlink => IncompleteReason::Symlink,
        SkipReason::Unreadable => IncompleteReason::Unreadable,
        SkipReason::Binary => IncompleteReason::Binary,
        SkipReason::Special => IncompleteReason::Special,
    }
}

#[cfg(test)]
mod tests {
    use super::reason_of;
    use torvon_vfs::SkipReason;

    #[test]
    fn every_walker_reason_has_a_contract_reason_of_the_same_name() {
        let names = [
            "too-large",
            "too-deep",
            "symlink-outside-root",
            "symlink",
            "unreadable",
            "binary",
            "special",
        ];
        let mapped: Vec<_> = SkipReason::ALL
            .iter()
            .map(|reason| reason_of(*reason).as_str())
            .collect();
        assert_eq!(mapped, names);
    }
}
