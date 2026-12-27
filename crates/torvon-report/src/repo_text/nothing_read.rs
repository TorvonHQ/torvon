//! The section that takes the place of the others when no file was read.

use crate::model::Report;
use crate::text_layout::heading;

/// `Languages read: …`.
pub(super) fn languages_line(report: &Report) -> String {
    let languages: Vec<&str> = report
        .coverage
        .languages
        .iter()
        .map(|language| language.language)
        .collect();
    format!("  Languages read: {}.", languages.join(", "))
}

pub(super) fn lines(report: &Report) -> Vec<String> {
    let skipped: u64 = report.coverage.skipped.iter().map(|(_, count)| count).sum();
    let mut lines = heading("Nothing to scan");
    lines.push("  No source file in a language that Scan reads was found.".to_string());
    lines.push(languages_line(report));
    lines.push(format!("  Files skipped: {skipped}."));
    lines.push("  This is not a pass: nothing was checked.".to_string());
    lines
}
