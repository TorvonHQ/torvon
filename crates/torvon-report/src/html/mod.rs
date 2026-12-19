//! The HTML format: one self-contained page, no script, nothing fetched.
//!
//! Boundary: a report in, one page out. Text from the scanned tree or a rule goes through [`escape::shown`] before
//! it is placed in the page, and every identifier is generated from an index.

// The page is built from many small formatted pieces; writing each through `fmt::Write` would add
// noise and change no output.
#![allow(clippy::format_collect, clippy::format_push_string)]

mod coverage_section;
pub(crate) mod escape;
mod findings_section;
mod groups_section;
mod libraries_section;
mod page;
mod pqc_mark;
mod pqc_section;
mod severity_class;
mod summary_section;
mod thousands;

use crate::error::ReportError;
use crate::model::Report;
use crate::reporter::Reporter;

/// Renders a report as one HTML page: a navbar, then the post-quantum counts, the summary, the coverage, the remediation
/// groups and the findings. Declared libraries
/// come last. A result with nothing found has the first three sections only.
#[derive(Debug, Clone, Copy, Default)]
pub struct HtmlReporter;

impl Reporter for HtmlReporter {
    fn render(&self, report: &Report) -> Result<String, ReportError> {
        let mut sections = pqc_section::pqc(report);
        sections.push_str(&summary_section::summary(report));
        sections.push_str(&coverage_section::coverage(report));
        if !report.findings.is_empty() {
            sections.push_str(&groups_section::groups(report));
            sections.push_str(&findings_section::findings(report));
        }
        if !report.libraries.is_empty() {
            sections.push_str(&libraries_section::libraries(report));
        }
        Ok(page::document(report, &sections))
    }
}
