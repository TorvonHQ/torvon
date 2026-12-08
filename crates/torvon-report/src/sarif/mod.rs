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
use crate::model::{above_informational, FindingView, LibraryView, Report, PQC_LIMIT};
use crate::reporter::Reporter;
use run_status::RunStatus;

/// Most results a run holds: GitHub code scanning rejects a run above it.
pub const MAX_SARIF_RESULTS: usize = 25_000;

const SCHEMA_URI: &str = "https://json.schemastore.org/sarif-2.1.0.json";

/// Renders a report as `torvon.sarif`: sorted keys, two-space indent, one trailing newline, no
/// timestamp, no fingerprint, no coverage block.
#[derive(Debug, Clone, Copy, Default)]
pub struct SarifReporter {
    /// Also list informational findings and declared libraries. Off by default, because code
    /// scanning turns every result into an alert.
    pub include_inventory: bool,
}

/// The entries of a run before the result limit, and what the report model already left out.
struct Candidates<'a> {
    findings: &'a [FindingView],
    libraries: &'a [LibraryView],
    left_out: u32,
}

impl SarifReporter {
    fn candidates(self, report: &Report) -> Candidates<'_> {
        if self.include_inventory {
            return Candidates {
                findings: &report.findings,
                libraries: &report.libraries,
                left_out: report.coverage.findings_left_out,
            };
        }
        // The findings are ordered by severity, so the informational ones come last.
        let alerts = report
            .findings
            .partition_point(|finding| above_informational(finding.severity));
        Candidates {
            findings: &report.findings[..alerts],
            libraries: &[],
            left_out: report.above_informational_left_out,
        }
    }
}

impl Reporter for SarifReporter {
    fn render(&self, report: &Report) -> Result<String, ReportError> {
        let all = self.candidates(report);
        let listed = &all.findings[..all.findings.len().min(MAX_SARIF_RESULTS)];
        let room = MAX_SARIF_RESULTS - listed.len();
        let libraries = &all.libraries[..all.libraries.len().min(room)];
        let cut = all.findings.len() - listed.len() + all.libraries.len() - libraries.len();
        let status = RunStatus::of(&report.coverage, all.left_out, cut);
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
                "tool": { "driver": driver_value::driver(report, listed, libraries) },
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
