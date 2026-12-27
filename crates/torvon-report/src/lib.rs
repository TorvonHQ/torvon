//! torvon-report: one findings model built from a scan result, and the formats that render it.
//!
//! Boundary: scan results in, text out. No filesystem access, no printing; `torvon-vfs` writes
//! the files and the command line chooses the formats.

mod display_text;
mod endpoint;
mod error;
pub mod explain;
mod findings_json;
mod html;
mod model;
mod repo_text;
mod reporter;
mod result_line;
mod sarif;
mod text_layout;

pub use display_text::visible;
pub use endpoint::overview as endpoint_overview;
pub use endpoint::{
    EndpointFinding, EndpointHtmlReporter, EndpointJsonReporter, EndpointReport, EndpointReporter,
    EndpointTextReporter, EndpointView, GroupView, RunFacts, TerminatorView,
};
pub use error::ReportError;
pub use findings_json::FindingsJsonReporter;
pub use html::HtmlReporter;
pub use model::{
    Coverage, FindingView, Group, GroupLocation, LanguageCoverage, LibraryView, PqcSummary, Report,
    ReportInput, SeverityCounts, Summary, MAX_LISTED_FINDINGS, NOT_MEASURED,
};
pub use repo_text::TextReporter;
pub use reporter::Reporter;
pub use sarif::{SarifReporter, MAX_SARIF_RESULTS};
