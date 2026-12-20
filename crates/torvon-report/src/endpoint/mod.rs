//! The report of an endpoint scan: its own model and formats, apart from the repository report.

mod certificate_json;
mod html;
mod json;
mod model;
pub mod overview;
mod text;

use crate::error::ReportError;

pub use html::EndpointHtmlReporter;
pub use json::EndpointJsonReporter;
pub use model::{
    EndpointFinding, EndpointReport, EndpointView, GroupView, RunFacts, TerminatorView,
};
pub use text::EndpointTextReporter;

/// Renders an endpoint report to text. The caller writes it; a renderer does no I/O.
pub trait EndpointReporter {
    /// The whole document, ready to write.
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError>;
}
