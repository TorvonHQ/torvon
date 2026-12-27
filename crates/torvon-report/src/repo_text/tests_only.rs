//! The rules that fired in test code only: the count and the first place.

use std::collections::BTreeSet;

use super::entry::{entries, more_rules, place, title, Entry};
use crate::model::Report;
use crate::text_layout::{heading, Paint};

/// The most rules listed.
const LISTED_RULES: usize = 10;

fn count(number: usize, one: &str, many: &str) -> String {
    let word = if number == 1 { one } else { many };
    format!("{number} {word}")
}

fn block(entry: &Entry<'_>, report: &Report, paint: Paint) -> Vec<String> {
    let files: BTreeSet<&str> = entry.test.iter().map(|f| f.file.as_str()).collect();
    let mut lines = vec![title(entry, report, paint)];
    if let Some(first) = entry.test.first() {
        lines.push(format!(
            "    {} in {}, first {}",
            count(entry.test.len(), "place", "places"),
            count(files.len(), "file", "files"),
            place(first)
        ));
    }
    lines
}

pub(super) fn lines(report: &Report, paint: Paint) -> Vec<String> {
    let all: Vec<Entry<'_>> = entries(report)
        .into_iter()
        .filter(|entry| entry.main.is_empty())
        .collect();
    if all.is_empty() {
        return Vec::new();
    }
    let mut lines = heading("Findings only in tests");
    lines.extend(
        all.iter()
            .take(LISTED_RULES)
            .flat_map(|entry| block(entry, report, paint)),
    );
    lines.extend(more_rules(all.len().saturating_sub(LISTED_RULES)));
    lines
}
