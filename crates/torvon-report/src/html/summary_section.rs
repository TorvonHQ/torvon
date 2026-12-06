//! Section 1: how many findings, by severity, by language and by context.

use torvon_cbom::Severity;

use super::escape::shown;
use super::severity_class::{color, label};
use super::thousands::thousands;
use crate::model::{Report, SeverityCounts, MAX_LISTED_FINDINGS};

/// Width of a bar in tenths of a percent, written as `12.3%`. A bar with any count is never
/// thinner than 0.6% so it stays visible.
fn width(count: u32, total: u32) -> String {
    if count == 0 || total == 0 {
        return "0%".to_string();
    }
    let tenths = (u64::from(count) * 1000 / u64::from(total)).clamp(6, 1000);
    format!("{}.{}%", tenths / 10, tenths % 10)
}

fn facts(report: &Report) -> String {
    let summary = &report.summary;
    format!(
        "<div class=\"big\">\n\
         <div><small>Findings found</small><b>{}</b></div>\n\
         <div><small>Files analyzed</small><b>{}</b></div>\n\
         <div><small>Parse errors</small><b>{}</b></div>\n\
         <div><small>Main / test</small><b>{} / {}</b></div>\n</div>\n",
        thousands(u64::from(summary.total)),
        thousands(u64::from(report.coverage.files_analyzed)),
        thousands(u64::from(report.coverage.files_with_parse_errors)),
        thousands(u64::from(summary.main)),
        thousands(u64::from(summary.test)),
    )
}

fn severity_rows(report: &Report) -> String {
    let counts = &report.summary.by_severity;
    let rows: String = Severity::ALL
        .iter()
        .map(|severity| {
            let count = counts.of(*severity);
            format!(
                "<div class=\"row{zero}\"><span class=\"lbl\"><i class=\"dot c-{class}\"></i>{label}</span>\
                 <div class=\"track\"><span class=\"c-{class}\" style=\"width:{width}\"></span></div>\
                 <b>{count}</b></div>\n",
                zero = if count == 0 { " zero" } else { "" },
                class = color(*severity),
                label = label(*severity),
                width = width(count, report.summary.total),
                count = thousands(u64::from(count)),
            )
        })
        .collect();
    format!("<div class=\"rows\">\n{rows}</div>\n")
}

fn language_row(language: &str, counts: &SeverityCounts) -> String {
    let cells: String = Severity::ALL
        .iter()
        .map(|severity| {
            let count = counts.of(*severity);
            format!(
                "<td class=\"n{dim}\">{}</td>",
                thousands(u64::from(count)),
                dim = if count == 0 { " dim" } else { "" }
            )
        })
        .collect();
    format!(
        "<tr><td class=\"mono\">{}</td>{cells}<td class=\"n\">{}</td></tr>\n",
        shown(language),
        thousands(u64::from(counts.total()))
    )
}

fn language_table(report: &Report) -> String {
    let head: String = Severity::ALL
        .iter()
        .map(|severity| format!("<th class=\"n\">{}</th>", label(*severity)))
        .collect();
    let rows: String = report
        .summary
        .by_language
        .iter()
        .map(|(language, counts)| language_row(language, counts))
        .collect();
    format!(
        "<div class=\"panel scroll\">\n<table>\n<thead><tr><th>Language</th>{head}<th class=\"n\">Total</th></tr></thead>\n\
         <tbody>\n{rows}</tbody>\n</table>\n</div>\n"
    )
}

fn left_out_notice(report: &Report) -> String {
    let left_out = report.coverage.findings_left_out;
    if left_out == 0 {
        return String::new();
    }
    format!(
        "<p class=\"notice\"><span>Showing {listed} of {total} findings.</span> {left_out} not listed: a report lists at most {limit}, \
         and the list runs from the most serious down, so none of the ones left out is more serious than the last one listed. \
         The counts above include them. The CBOM, when written, lists all of them.</p>\n",
        listed = thousands((report.findings.len() + report.libraries.len()) as u64),
        total = thousands(u64::from(report.summary.total)),
        left_out = thousands(u64::from(left_out)),
        limit = thousands(MAX_LISTED_FINDINGS as u64),
    )
}

/// Section 1.
pub(super) fn summary(report: &Report) -> String {
    let detail = if report.summary.total == 0 {
        let sentence = if report.coverage.files_analyzed == 0 {
            "No finding was raised, and no file was analyzed."
        } else {
            "No finding was raised."
        };
        format!("<p class=\"clean\">{sentence}</p>\n")
    } else {
        language_table(report)
    };
    format!(
        "<section id=\"section-1\" aria-label=\"Summary\">\n<h2>Summary</h2>\n<div class=\"head\">\n{facts}{rows}</div>\n{notice}{detail}</section>\n",
        facts = facts(report),
        rows = severity_rows(report),
        notice = left_out_notice(report),
    )
}

#[cfg(test)]
mod tests {
    use super::width;

    #[test]
    fn a_bar_is_a_share_of_the_total_in_tenths_of_a_percent() {
        assert_eq!(width(3, 10), "30.0%");
        assert_eq!(width(5, 10), "50.0%");
        assert_eq!(width(10, 10), "100.0%");
    }

    #[test]
    fn a_small_count_still_has_a_visible_bar_and_zero_has_none() {
        assert_eq!(width(1, 1_000_000), "0.6%");
        assert_eq!(width(0, 10), "0%");
        assert_eq!(width(5, 0), "0%");
    }

    #[test]
    fn a_bar_never_passes_the_whole_width() {
        assert_eq!(width(30, 10), "100.0%");
    }
}
