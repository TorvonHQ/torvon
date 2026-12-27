//! What this run did not see, then the main limits of the tool and how many more there are.

use std::collections::BTreeMap;

use crate::model::{Report, LIMIT_INDIRECTION, LIMIT_KEY_FILES, LIMIT_LANGUAGES, NOT_MEASURED};
use crate::text_layout::{heading, paragraph};

const MAIN_LIMITS: [&str; 3] = [LIMIT_LANGUAGES, LIMIT_INDIRECTION, LIMIT_KEY_FILES];

fn parse_errors(report: &Report) -> Option<String> {
    let count = report.coverage.files_with_parse_errors;
    let files = if count == 1 { "file" } else { "files" };
    (count > 0).then(|| {
        format!(
            "{count} {files} had syntax that could not be read in full; \
             findings there may be missing."
        )
    })
}

fn incomplete(report: &Report) -> Option<String> {
    let coverage = &report.coverage;
    let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in &coverage.incomplete {
        *reasons.entry(entry.reason.as_str()).or_insert(0) += 1;
    }
    let count = coverage.incomplete.len() + coverage.incomplete_more as usize;
    let mut parts: Vec<String> = reasons
        .iter()
        .map(|(reason, found)| format!("{reason} {found}"))
        .collect();
    if coverage.incomplete_more > 0 {
        parts.push(format!("{} more", coverage.incomplete_more));
    }
    let entries = if count == 1 {
        "entry was"
    } else {
        "entries were"
    };
    (count > 0).then(|| {
        format!(
            "{count} {entries} not fully analyzed ({}); findings there may be missing.",
            parts.join(", ")
        )
    })
}

fn left_out(report: &Report) -> Option<String> {
    let count = report.coverage.findings_left_out;
    (count > 0).then(|| format!("{count} findings are counted but not listed."))
}

fn item(text: &str) -> Vec<String> {
    paragraph("  - ", "    ", text)
}

pub(super) fn lines(report: &Report) -> Vec<String> {
    let mut lines = heading("Not measured");
    let of_the_run = [parse_errors(report), incomplete(report), left_out(report)];
    for text in of_the_run.iter().flatten() {
        lines.extend(item(text));
    }
    for limit in MAIN_LIMITS {
        lines.extend(item(&format!("{limit}.")));
    }
    let more = NOT_MEASURED.len().saturating_sub(MAIN_LIMITS.len());
    lines.extend(item(&format!(
        "{more} more limits, listed by --format html"
    )));
    lines
}
