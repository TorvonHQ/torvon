//! What the scan covered, what it skipped and what it does not measure.

use torvon_cbom::{IncompleteEntry, MAX_INCOMPLETE_ENTRIES};
use torvon_detect::ScanSummary;
use torvon_rules::{Language, RuleSet};

/// One searched language and what the scan did with its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageCoverage {
    /// Language identifier.
    pub language: &'static str,
    /// Rules the catalogue has for it.
    pub rules: usize,
    /// Files of the language that were searched.
    pub files_analyzed: u32,
    /// Searched files whose parse had errors.
    pub files_with_parse_errors: u32,
}

/// The coverage block of a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    /// The searched languages, in catalogue order.
    pub languages: Vec<LanguageCoverage>,
    /// Source files searched, of all languages.
    pub files_analyzed: u32,
    /// Searched files whose parse had errors.
    pub files_with_parse_errors: u32,
    /// Configuration files read.
    pub config_files: u32,
    /// Dependency files read.
    pub manifest_files: u32,
    /// The nine skip counters by name, `not-source` first.
    pub skipped: Vec<(&'static str, u64)>,
    /// Named entries not fully analyzed, at most the CBOM limit.
    pub incomplete: Vec<IncompleteEntry>,
    /// Incomplete entries beyond the named ones.
    pub incomplete_more: u32,
    /// Findings found but not listed because of the listing limit; zero when all are listed.
    pub findings_left_out: u32,
}

fn language_coverage(
    language: Language,
    summary: &ScanSummary,
    rules: &dyn RuleSet,
) -> LanguageCoverage {
    let count = rules
        .rules()
        .iter()
        .filter(|rule| rule.language == language)
        .count();
    let files = summary.by_language.of(language);
    LanguageCoverage {
        language: language.as_str(),
        rules: count,
        files_analyzed: files.analyzed,
        files_with_parse_errors: files.with_parse_errors,
    }
}

/// The languages the content names as searched. Content without coverage (not from a scan) gives
/// every language with rules; a coverage that names none gives none.
fn searched_languages(
    searched: Option<&[String]>,
    summary: &ScanSummary,
    rules: &dyn RuleSet,
) -> Vec<LanguageCoverage> {
    Language::ALL
        .iter()
        .map(|language| language_coverage(*language, summary, rules))
        .filter(|entry| match searched {
            None => entry.rules > 0,
            Some(ids) => ids.iter().any(|id| id == entry.language),
        })
        .collect()
}

impl Coverage {
    pub(super) fn of(
        searched: Option<&[String]>,
        summary: &ScanSummary,
        rules: &dyn RuleSet,
        findings_left_out: u32,
    ) -> Self {
        Self {
            languages: searched_languages(searched, summary, rules),
            files_analyzed: summary.files_analyzed,
            files_with_parse_errors: summary.files_with_parse_errors,
            config_files: summary.config_files,
            manifest_files: summary.manifest_files,
            skipped: summary.skip_counts(),
            incomplete: summary
                .incomplete
                .iter()
                .take(MAX_INCOMPLETE_ENTRIES)
                .cloned()
                .collect(),
            incomplete_more: summary.incomplete_more,
            findings_left_out,
        }
    }
}
