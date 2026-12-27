//! The closing section: what was found, and how the run ends.

use torvon_cbom::Severity;

use super::{nothing_read as nothing, TextReporter};
use crate::model::{above_informational, Report};
use crate::result_line;
use crate::text_layout::heading;

/// `first`, then how the run ended.
fn ending(first: &str, run: &TextReporter) -> String {
    let note = result_line::exit_note(run.exit_code, run.fail_on, run.strict_failed);
    format!("  {first}   {note}")
}

fn quantum(report: &Report) -> String {
    let all = report.pqc.vulnerable();
    let tests = report.pqc.vulnerable_in_tests;
    format!(
        "  {all} quantum-vulnerable: {} in code, {tests} in tests",
        all.saturating_sub(tests)
    )
}

pub(super) fn lines(report: &Report, run: &TextReporter) -> Vec<String> {
    let found = Severity::ALL
        .iter()
        .any(|s| above_informational(*s) && report.summary.by_severity.of(*s) > 0);
    let mut lines = heading("Result");
    if report.coverage.files_analyzed == 0 {
        let note = "  No source file was checked. This is not a pass for the source code.";
        lines.push(note.to_string());
        lines.push(nothing::languages_line(report));
    } else if !found {
        let note =
            "  No finding above informational. This does not show that nothing is vulnerable.";
        lines.push(note.to_string());
    }
    if found {
        lines.push(quantum(report));
    }
    let counts = result_line::counts(|s| report.summary.by_severity.of(s) as usize);
    lines.push(ending(&counts, run));
    lines
}

/// The result when no file was read.
pub(super) fn nothing_read(run: &TextReporter) -> Vec<String> {
    let mut lines = heading("Result");
    lines.push(ending("0 files analyzed", run));
    lines
}
