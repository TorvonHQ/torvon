//! The text report of a repository scan, for a person at a terminal.

mod algorithm_line;
mod entry;
mod findings;
mod header;
mod inventory;
mod not_measured;
mod nothing_read;
mod result;
mod shown_name;
mod summary;
mod tests_only;

use crate::error::ReportError;
use crate::model::Report;
use crate::reporter::Reporter;
use crate::text_layout::Paint;

/// The text report, with the facts of the run that the report model does not hold.
#[derive(Debug, Clone, Copy)]
pub struct TextReporter {
    /// The version the header states.
    pub tool_version: &'static str,
    /// Whether severities carry ANSI color.
    pub color: bool,
    /// The exit code of the run.
    pub exit_code: u8,
    /// The `--fail-on` value.
    pub fail_on: &'static str,
    /// Whether `--strict` made the run exit 1.
    pub strict_failed: bool,
}

/// No file was read and none was left incomplete.
fn nothing_to_scan(report: &Report) -> bool {
    let coverage = &report.coverage;
    coverage.files_analyzed == 0
        && coverage.config_files == 0
        && coverage.manifest_files == 0
        && coverage.incomplete.is_empty()
}

impl Reporter for TextReporter {
    fn render(&self, report: &Report) -> Result<String, ReportError> {
        let paint = Paint { color: self.color };
        let mut lines = vec![header::line(report, self.tool_version)];
        if nothing_to_scan(report) {
            lines.extend(nothing_read::lines(report));
            lines.extend(result::nothing_read(self));
        } else {
            lines.extend(summary::lines(report, paint));
            lines.extend(findings::lines(report, paint));
            lines.extend(tests_only::lines(report, paint));
            lines.extend(inventory::lines(report));
            lines.extend(not_measured::lines(report));
            lines.extend(result::lines(report, self));
        }
        Ok(lines.join("\n") + "\n")
    }
}
