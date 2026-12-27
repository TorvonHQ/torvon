//! The counts of one scan, and the rule that turns them into a pass or a failure.
//!
//! Holds numbers and relative paths only; no source text.

use torvon_cbom::{IncompleteEntry, IncompleteReason, MAX_INCOMPLETE_ENTRIES};
use torvon_rules::Severity;
use torvon_vfs::{SkipCounters, SkipReason};

use super::language_counts::LanguageCounts;
use super::tally::reason_of;
use crate::manifest::ManifestFormat;

/// [`fails_strict`], and also a manifest read as binary: a UTF-16 one is text that was lost.
fn entry_fails_strict(entry: &IncompleteEntry) -> bool {
    fails_strict(entry.reason)
        || (entry.reason == IncompleteReason::Binary
            && ManifestFormat::of_path(&entry.file).is_some())
}

/// What a scan counted. The exit-code policy lives here, not in the command line crate.
#[derive(Debug, Clone, Default)]
pub struct ScanSummary {
    /// Source files read and searched, those that stopped early or had parse errors included.
    pub files_analyzed: u32,
    /// Searched files whose parse had errors.
    pub files_with_parse_errors: u32,
    /// Dependency manifests and lock files read for known libraries.
    pub manifest_files: u32,
    /// Configuration files read and searched (`appsettings*.json`, `web*.config`, `app.config`).
    /// Not part of `files_analyzed`, so the coverage of the CBOM does not move.
    pub config_files: u32,
    /// Configuration files whose parse had errors; not part of `files_with_parse_errors`.
    pub config_parse_errors: u32,
    /// Entries that are not source of a searched language; never read.
    pub not_source: u32,
    /// TypeScript declaration files met (`.d.ts`, `.d.mts`, `.d.cts`); never read.
    pub declaration_files: u32,
    /// Matches dropped because no safe algorithm name could be kept for them.
    pub rejected_captures: u32,
    /// Named entries not fully analyzed, sorted by path then reason, at most
    /// [`MAX_INCOMPLETE_ENTRIES`].
    pub incomplete: Vec<IncompleteEntry>,
    /// Entries beyond the named ones.
    pub incomplete_more: u32,
    /// How many of all the incomplete entries make `--strict` fail.
    pub strict_incomplete: u32,
    /// The walker's counters.
    pub skipped: SkipCounters,
    /// Searched files and parse errors per rule language.
    pub by_language: LanguageCounts,
    /// Findings per severity, in the order of [`Severity::ALL`].
    pub findings_by_severity: [u32; 5],
    /// Findings of a rule that is quantum-vulnerable. It changes no gate.
    pub pqc_vulnerable: u32,
}

/// The reasons that make an incomplete scan fail under `--strict`: the source was not seen or
/// not finished. A binary file, a symlink or a special file is not source that was lost.
#[must_use]
pub const fn fails_strict(reason: IncompleteReason) -> bool {
    matches!(
        reason,
        IncompleteReason::TimeLimit
            | IncompleteReason::MatchLimit
            | IncompleteReason::ParseUnfinished
            | IncompleteReason::TooLarge
            | IncompleteReason::TooDeep
            | IncompleteReason::Unreadable
    )
}

impl ScanSummary {
    /// Counts one finding of `severity`.
    pub fn count_finding(&mut self, severity: Severity) {
        let slot = Severity::ALL
            .iter()
            .position(|candidate| *candidate == severity)
            .unwrap_or(0);
        self.findings_by_severity[slot] = self.findings_by_severity[slot].saturating_add(1);
    }

    /// Every skip counter by name, in a fixed order: `not-source`, `declaration-file`, then the
    /// walker's reasons in the order of [`SkipReason::ALL`]. Names and numbers only.
    #[must_use]
    pub fn skip_counts(&self) -> Vec<(&'static str, u64)> {
        let mut counts = vec![
            ("not-source", u64::from(self.not_source)),
            ("declaration-file", u64::from(self.declaration_files)),
        ];
        counts.extend(
            SkipReason::ALL
                .iter()
                .map(|reason| (reason_of(*reason).as_str(), self.skipped.count(*reason))),
        );
        counts
    }

    /// The entries the walk did not offer, by reason, without the reasons that found none.
    #[must_use]
    pub fn walker_skip_counts(&self) -> Vec<(&'static str, u64)> {
        SkipReason::ALL
            .iter()
            .map(|reason| (reason_of(*reason).as_str(), self.skipped.count(*reason)))
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    /// Source and configuration files that were read and searched. Zero means the scan saw
    /// nothing to search, which the command line warns about.
    #[must_use]
    pub fn files_searched(&self) -> u32 {
        self.files_analyzed.saturating_add(self.config_files)
    }

    /// Total findings.
    #[must_use]
    pub fn findings_total(&self) -> u32 {
        self.findings_by_severity.iter().sum()
    }

    /// Findings of one severity.
    #[must_use]
    pub fn findings_of(&self, severity: Severity) -> u32 {
        Severity::ALL
            .iter()
            .position(|candidate| *candidate == severity)
            .map_or(0, |slot| self.findings_by_severity[slot])
    }

    /// Sets the incomplete list from every entry found: sorts, removes repeats, counts those
    /// that fail `--strict` over the whole list, then names the first
    /// [`MAX_INCOMPLETE_ENTRIES`] and counts the rest.
    pub fn set_incomplete(&mut self, mut entries: Vec<IncompleteEntry>) {
        entries.sort();
        entries.dedup();
        self.strict_incomplete = count(entries.iter().filter(|e| entry_fails_strict(e)).count());
        self.incomplete_more = count(entries.len().saturating_sub(MAX_INCOMPLETE_ENTRIES));
        entries.truncate(MAX_INCOMPLETE_ENTRIES);
        self.incomplete = entries;
    }

    /// True when the run must exit 1: a finding at least as serious as `threshold` (none
    /// means no severity gate), or, with `strict`, an incomplete scan.
    #[must_use]
    pub fn gate(&self, threshold: Option<Severity>, strict: bool) -> bool {
        let by_severity = threshold.is_some_and(|limit| {
            Severity::ALL
                .iter()
                .zip(self.findings_by_severity)
                .any(|(severity, found)| *severity <= limit && found > 0)
        });
        by_severity || (strict && self.strict_incomplete > 0)
    }
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::{fails_strict, ScanSummary};
    use torvon_cbom::{IncompleteEntry, IncompleteReason, MAX_INCOMPLETE_ENTRIES};
    use torvon_rules::Severity;

    fn entry(file: &str, reason: IncompleteReason) -> IncompleteEntry {
        IncompleteEntry {
            file: file.to_string(),
            reason,
        }
    }

    fn with(severities: &[Severity]) -> ScanSummary {
        let mut summary = ScanSummary::default();
        for severity in severities {
            summary.count_finding(*severity);
        }
        summary
    }

    #[test]
    fn a_finding_at_or_above_the_threshold_fails_and_below_it_passes() {
        let one_high = with(&[Severity::High]);
        assert!(one_high.gate(Some(Severity::High), false));
        assert!(one_high.gate(Some(Severity::Medium), false));
        assert!(one_high.gate(Some(Severity::Info), false));
        assert!(!one_high.gate(Some(Severity::Critical), false));
        assert!(!one_high.gate(None, false));
    }

    #[test]
    fn a_clean_scan_passes_every_threshold() {
        let clean = ScanSummary::default();
        for severity in Severity::ALL {
            assert!(!clean.gate(Some(*severity), false));
        }
    }

    #[test]
    fn counts_are_kept_per_severity() {
        let summary = with(&[Severity::High, Severity::High, Severity::Info]);
        assert_eq!(summary.findings_of(Severity::High), 2);
        assert_eq!(summary.findings_of(Severity::Info), 1);
        assert_eq!(summary.findings_total(), 3);
    }

    #[test]
    fn strict_fails_only_for_source_that_was_lost() {
        for reason in IncompleteReason::ALL {
            let mut summary = ScanSummary::default();
            summary.set_incomplete(vec![entry("A.java", *reason)]);
            assert_eq!(
                summary.gate(None, true),
                fails_strict(*reason),
                "{reason:?}"
            );
            assert!(!summary.gate(None, false), "{reason:?} without --strict");
        }
        assert!(!fails_strict(IncompleteReason::Binary));
        assert!(fails_strict(IncompleteReason::TooLarge));
    }

    #[test]
    fn the_list_is_sorted_without_repeats_and_capped_but_strict_sees_all() {
        let mut entries: Vec<_> = (0..=MAX_INCOMPLETE_ENTRIES + 5)
            .map(|n| entry(&format!("f{n:05}.java"), IncompleteReason::Binary))
            .collect();
        entries.push(entry("zzz.java", IncompleteReason::TimeLimit));
        entries.push(entry("zzz.java", IncompleteReason::TimeLimit));
        let mut summary = ScanSummary::default();
        summary.set_incomplete(entries);
        assert_eq!(summary.incomplete.len(), MAX_INCOMPLETE_ENTRIES);
        assert_eq!(summary.incomplete[0].file, "f00000.java");
        assert_eq!(summary.incomplete_more, 7);
        assert_eq!(summary.strict_incomplete, 1);
        assert!(summary.gate(None, true));
    }
}
