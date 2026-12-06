//! Section 2: what the scan covered, skipped and does not measure.

use super::escape::shown;
use super::thousands::thousands;
use crate::model::{Coverage, LanguageCoverage, Report, NOT_MEASURED};

fn language_row(entry: &LanguageCoverage) -> String {
    format!(
        "<tr><td class=\"mono\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td></tr>\n",
        entry.language,
        thousands(entry.rules as u64),
        thousands(u64::from(entry.files_analyzed)),
        thousands(u64::from(entry.files_with_parse_errors)),
    )
}

fn language_table(coverage: &Coverage) -> String {
    let rows: String = coverage.languages.iter().map(language_row).collect();
    format!(
        "<div class=\"panel scroll\">\n<table>\n<thead><tr><th>Language</th><th class=\"n\">Rules</th>\
         <th class=\"n\">Files analyzed</th><th class=\"n\">Parse errors</th></tr></thead>\n<tbody>\n{rows}</tbody>\n</table>\n</div>\n"
    )
}

fn skipped_panel(coverage: &Coverage) -> String {
    let rows: String = coverage
        .skipped
        .iter()
        .map(|(name, count)| {
            format!(
                "<tr{dim}><td class=\"mono\">{name}</td><td class=\"n\">{}</td></tr>\n",
                thousands(*count),
                dim = if *count == 0 { " class=\"dim\"" } else { "" }
            )
        })
        .collect();
    format!(
        "<div class=\"panel scroll\">\n<h3>Skipped</h3>\n<table><tbody>\n{rows}</tbody></table>\n</div>\n"
    )
}

fn incomplete_rows(coverage: &Coverage) -> String {
    let mut rows: String = coverage
        .incomplete
        .iter()
        .map(|entry| {
            format!(
                "<tr><td class=\"mono\">{}</td><td class=\"mono dim\">{}</td></tr>\n",
                shown(&entry.file),
                entry.reason.as_str()
            )
        })
        .collect();
    if coverage.incomplete.is_empty() {
        rows.push_str("<tr class=\"dim\"><td colspan=\"2\">None</td></tr>\n");
    }
    if coverage.incomplete_more > 0 {
        rows.push_str(&format!(
            "<tr class=\"more\"><td colspan=\"2\">and {} more, not named</td></tr>\n",
            thousands(u64::from(coverage.incomplete_more))
        ));
    }
    rows
}

fn incomplete_panel(coverage: &Coverage) -> String {
    format!(
        "<div class=\"panel scroll\">\n<h3>Incomplete files</h3>\n<table><tbody>\n{}</tbody></table>\n</div>\n",
        incomplete_rows(coverage)
    )
}

fn not_measured_panel() -> String {
    let items: String = NOT_MEASURED
        .iter()
        .map(|line| format!("<li>{line}</li>\n"))
        .collect();
    format!("<div class=\"panel\">\n<h3>Not measured</h3>\n<ul>\n{items}</ul>\n</div>\n")
}

fn left_out_line(coverage: &Coverage) -> String {
    if coverage.findings_left_out == 0 {
        return String::new();
    }
    format!(
        "<p class=\"note\">Findings found but not listed because of the limit: {}.</p>\n",
        thousands(u64::from(coverage.findings_left_out))
    )
}

/// Section 2.
pub(super) fn coverage(report: &Report) -> String {
    let coverage = &report.coverage;
    format!(
        "<section id=\"section-2\" aria-label=\"Coverage and what was not measured\">\n\
         <h2>Coverage and what was not measured</h2>\n{languages}\
         <p class=\"note\">Source code was searched only for the languages listed. A language with 0 files analyzed had no source file searched.</p>\n\
         {left_out}<div class=\"cols\">\n{skipped}{incomplete}{not_measured}</div>\n</section>\n",
        languages = language_table(coverage),
        left_out = left_out_line(coverage),
        skipped = skipped_panel(coverage),
        incomplete = incomplete_panel(coverage),
        not_measured = not_measured_panel(),
    )
}
