//! The port every output format implements.

use crate::error::ReportError;
use crate::model::Report;

/// Renders a report to text. The caller writes the text; a renderer does no I/O.
pub trait Reporter {
    /// The whole document, ready to write.
    fn render(&self, report: &Report) -> Result<String, ReportError>;
}
