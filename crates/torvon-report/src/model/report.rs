//! The report: one model every format renders.

use std::collections::BTreeMap;

use torvon_cbom::{CbomContent, Severity};
use torvon_rules::RuleSet;

use super::coverage::Coverage;
use super::findings::{sorted, FindingView, MAX_LISTED_FINDINGS};
use super::groups::{group, Group};
use super::input::ReportInput;
use super::libraries::{self, LibraryView};
use super::pqc::PqcSummary;
use super::summary::Summary;
use crate::error::ReportError;

/// What a scan found and covered, in the order a report lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The tool line, as the caller formatted it.
    pub tool: String,
    /// Counts of all findings found.
    pub summary: Summary,
    /// Post-quantum counts of all findings found.
    pub pqc: PqcSummary,
    /// The listed findings in report order, at most [`MAX_LISTED_FINDINGS`].
    pub findings: Vec<FindingView>,
    /// The declared libraries, listed apart from findings; both lists together hold at most
    /// [`MAX_LISTED_FINDINGS`], findings first.
    pub libraries: Vec<LibraryView>,
    /// The listed findings grouped by rule.
    pub groups: Vec<Group>,
    /// What the scan covered and did not measure.
    pub coverage: Coverage,
    /// The title of each rule that has one, by rule id.
    pub rule_titles: BTreeMap<String, String>,
    /// The recommendation of each rule, by rule id, without the note a finding may add.
    pub rule_recommendations: BTreeMap<String, String>,
    /// Findings above informational that are not listed.
    pub above_informational_left_out: u32,
}

impl Report {
    /// Builds the report of a scan. Fails when the scan result breaks the CBOM contract.
    pub fn build(input: &ReportInput<'_>) -> Result<Self, ReportError> {
        input.content.check()?;
        let (findings, left_out) = sorted(input.content, MAX_LISTED_FINDINGS);
        let groups = group(&findings);
        let (libraries, libraries_out) =
            libraries::sorted(input.content, MAX_LISTED_FINDINGS - findings.len());
        let left_out = left_out.saturating_add(libraries_out);
        let searched = input
            .content
            .coverage
            .as_ref()
            .map(|coverage| coverage.searched_languages.as_slice());
        let coverage = Coverage::of(
            searched,
            input.summary,
            input.rules,
            u32::try_from(left_out).unwrap_or(u32::MAX),
        );
        let above_informational_left_out = above_informational_left_out(input.content, &findings);
        Ok(Self {
            tool: input.tool.to_string(),
            summary: Summary::of(input.content),
            pqc: PqcSummary::of(input.content, &coverage.languages, input.rules),
            findings,
            libraries,
            groups,
            coverage,
            rule_titles: rule_titles(input.rules),
            rule_recommendations: rule_recommendations(input.rules),
            above_informational_left_out,
        })
    }
}

fn rule_titles(rules: &dyn RuleSet) -> BTreeMap<String, String> {
    rules
        .rules()
        .iter()
        .filter_map(|rule| Some((rule.id.clone(), rule.title.clone()?)))
        .collect()
}

fn rule_recommendations(rules: &dyn RuleSet) -> BTreeMap<String, String> {
    rules
        .rules()
        .iter()
        .map(|rule| (rule.id.clone(), rule.recommendation.clone()))
        .collect()
}

/// Whether a severity is above the inventory level.
pub(crate) fn above_informational(severity: Severity) -> bool {
    severity != Severity::Informational
}

fn above_informational_left_out(content: &CbomContent, listed: &[FindingView]) -> u32 {
    let found = content
        .findings
        .iter()
        .filter(|finding| above_informational(finding.severity))
        .count();
    let kept = listed
        .iter()
        .filter(|finding| above_informational(finding.severity))
        .count();
    u32::try_from(found.saturating_sub(kept)).unwrap_or(u32::MAX)
}
