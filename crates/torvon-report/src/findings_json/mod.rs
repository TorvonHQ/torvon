//! The findings JSON format: `torvon.findings.json`, schema 1.
//!
//! Boundary: a report in, one document out. The shape is in
//! `schemas/findings-v1.schema.json`; every string from the tree or a rule goes through
//! [`crate::visible`] before it is placed in the document.

mod coverage_value;
mod finding_value;
mod library_value;
mod pqc_value;
mod summary_value;

use serde_json::{json, Value};

use crate::display_text::visible;
use crate::error::ReportError;
use crate::model::Report;
use crate::reporter::Reporter;

/// The `schema` number of the document. A removal or a change of meaning is a new number.
const SCHEMA_NUMBER: u32 = 1;
/// The address of the schema of this number. Nothing fetches it.
const SCHEMA_ADDRESS: &str = "https://docs.torvon.io/schemas/findings/v1.json";

/// Renders a report as `torvon.findings.json`: sorted keys, two-space indent, one trailing
/// newline, no timestamp.
#[derive(Debug, Clone, Copy, Default)]
pub struct FindingsJsonReporter;

impl Reporter for FindingsJsonReporter {
    fn render(&self, report: &Report) -> Result<String, ReportError> {
        let document = json!({
            "$schema": SCHEMA_ADDRESS,
            "schema": SCHEMA_NUMBER,
            "tool": visible(&report.tool),
            "summary": summary_value::summary(&report.summary, &report.pqc),
            "findings": report.findings.iter().map(finding_value::finding).collect::<Vec<Value>>(),
            "groups": report.groups.iter().map(finding_value::group).collect::<Vec<Value>>(),
            "libraries": report.libraries.iter().map(library_value::library).collect::<Vec<Value>>(),
            "coverage": coverage_value::coverage(&report.coverage, &report.pqc),
        });
        let mut text =
            serde_json::to_string_pretty(&document).map_err(|_| ReportError::Serialize)?;
        text.push('\n');
        Ok(text)
    }
}
