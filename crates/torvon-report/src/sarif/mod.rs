//! The SARIF format: `torvon.sarif`, SARIF 2.1.0.
//!
//! Boundary: a report in, one document out. Every string from the tree or a rule goes through
//! [`crate::visible`], and the path goes through percent-encoding, before it is placed in the
//! document.

mod driver_value;
mod library_result;
mod result_value;
mod rule_value;
mod run_status;
mod uri;

use serde_json::{json, Value};

use crate::error::ReportError;
use crate::model::{Report, PQC_LIMIT};
use crate::reporter::Reporter;
use run_status::RunStatus;

/// Most results a run holds: GitHub code scanning rejects a run above it.
pub const MAX_SARIF_RESULTS: usize = 25_000;

const SCHEMA_URI: &str = "https://json.schemastore.org/sarif-2.1.0.json";

/// Renders a report as `torvon.sarif`: sorted keys, two-space indent, one trailing newline, no
/// timestamp, no fingerprint, no coverage block.
#[derive(Debug, Clone, Copy, Default)]
pub struct SarifReporter;

impl Reporter for SarifReporter {
    fn render(&self, report: &Report) -> Result<String, ReportError> {
        let listed = &report.findings[..report.findings.len().min(MAX_SARIF_RESULTS)];
        let room = MAX_SARIF_RESULTS - listed.len();
        let libraries = &report.libraries[..report.libraries.len().min(room)];
        let left_out =
            report.findings.len() - listed.len() + report.libraries.len() - libraries.len();
        let status = RunStatus::of(&report.coverage, left_out);
        let results: Vec<Value> = listed
            .iter()
            .map(result_value::result)
            .chain(libraries.iter().map(library_result::result))
            .collect();
        let mut properties = status.properties();
        properties["pqc_limit"] = json!(PQC_LIMIT);
        let document = json!({
            "$schema": SCHEMA_URI,
            "version": "2.1.0",
            "runs": [{
                "tool": { "driver": driver_value::driver(&report.tool, listed, libraries) },
                "invocations": [{ "executionSuccessful": status.complete() }],
                "results": results,
                "properties": properties,
            }],
        });
        let mut text =
            serde_json::to_string_pretty(&document).map_err(|_| ReportError::Serialize)?;
        text.push('\n');
        Ok(text)
    }
}
