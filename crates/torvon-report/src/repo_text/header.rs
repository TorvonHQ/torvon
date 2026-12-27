//! The first line: the tool, and how many source files of each language were analyzed.

use crate::model::Report;

pub(super) fn line(report: &Report, version: &str) -> String {
    let count = report.coverage.files_analyzed;
    let plural = if count == 1 { "" } else { "s" };
    let languages: Vec<String> = report
        .coverage
        .languages
        .iter()
        .filter(|language| language.files_analyzed > 0)
        .map(|language| format!("{} {}", language.language, language.files_analyzed))
        .collect();
    let split = if languages.is_empty() {
        String::new()
    } else {
        format!(" ({})", languages.join(", "))
    };
    format!("Torvon Scan {version} · repo · {count} source file{plural}{split}")
}
