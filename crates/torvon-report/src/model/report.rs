//! The report: one model every format renders.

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
        Ok(Self {
            tool: input.tool.to_string(),
            summary: Summary::of(input.content),
            pqc: PqcSummary::of(input.content, &coverage.languages, input.rules),
            findings,
            libraries,
            groups,
            coverage,
        })
    }
}
