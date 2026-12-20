//! The text report: a summary, one block per target, the findings by rule, what was not
//! measured and the result.

mod heading;
mod not_measured;
mod paint;
mod result;
mod rules;
mod summary;
mod target;

use paint::Paint;

use super::model::EndpointReport;
use super::{overview, EndpointReporter};
use crate::error::ReportError;

/// The text report.
#[derive(Debug, Clone, Copy)]
pub struct EndpointTextReporter {
    /// Whether severities carry ANSI color.
    pub color: bool,
    /// Whether the target blocks are left out.
    pub summary_only: bool,
}

impl EndpointReporter for EndpointTextReporter {
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError> {
        let paint = Paint { color: self.color };
        let ordered = overview::ordered(&report.targets);
        let count = ordered.len();
        let plural = if count == 1 { "" } else { "s" };
        let mut lines = vec![format!(
            "Torvon Scan {} · endpoint · {count} target{plural}",
            report.run.tool_version
        )];
        lines.extend(summary::lines(&ordered, paint));
        if !self.summary_only {
            for view in &ordered {
                lines.extend(target::lines(view, paint));
            }
        }
        lines.extend(rules::lines(&ordered, paint));
        lines.extend(not_measured::lines(&ordered));
        lines.extend(result::lines(&ordered, &report.run));
        Ok(lines.join("\n") + "\n")
    }
}
