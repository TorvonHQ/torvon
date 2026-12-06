//! What a report is built from.

use torvon_cbom::CbomContent;
use torvon_detect::ScanSummary;
use torvon_rules::RuleSet;

/// The scan result, the rules it ran with and the tool line.
pub struct ReportInput<'a> {
    /// Assets, findings and coverage of the scan.
    pub content: &'a CbomContent,
    /// The counts of the scan. Only counts are read, never its exit-code policy.
    pub summary: &'a ScanSummary,
    /// The rules the scan ran with, for the coverage status of each language.
    pub rules: &'a dyn RuleSet,
    /// `torvon <semver> (<revision>) cyclonedx-<spec> rules-<count>`, formatted by the caller.
    pub tool: &'a str,
}
