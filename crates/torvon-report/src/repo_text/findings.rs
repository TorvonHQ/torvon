//! The findings outside tests, one entry per rule and recommendation.

use super::entry::{entries, more_rules, place, title, Entry};
use super::shown_name;
use crate::display_text::visible;
use crate::model::Report;
use crate::text_layout::{heading, paragraph, Paint};

/// The most rules listed.
const LISTED_RULES: usize = 20;
/// The most places listed for one rule.
const LISTED_PLACES: usize = 5;

fn places(entry: &Entry<'_>) -> Vec<String> {
    let listed: Vec<(String, String)> = entry
        .main
        .iter()
        .take(LISTED_PLACES)
        .map(|finding| (shown_name::of(finding), place(finding)))
        .collect();
    let width = listed.iter().map(|(name, _)| name.chars().count()).max();
    let width = width.unwrap_or(0);
    listed
        .iter()
        .map(|(name, place)| format!("    {name:width$}  {place}"))
        .collect()
}

/// `+ 1 more here, 10 more in tests`.
fn rest(entry: &Entry<'_>) -> Option<String> {
    let here = entry.main.len().saturating_sub(LISTED_PLACES);
    let mut parts = Vec::new();
    if here > 0 {
        parts.push(format!("{here} more here"));
    }
    if !entry.test.is_empty() {
        parts.push(format!("{} more in tests", entry.test.len()));
    }
    (!parts.is_empty()).then(|| format!("    + {}", parts.join(", ")))
}

fn block(entry: &Entry<'_>, report: &Report, paint: Paint) -> Vec<String> {
    let mut lines = vec![String::new(), title(entry, report, paint)];
    lines.extend(places(entry));
    lines.extend(rest(entry));
    let fix = visible(&entry.group.recommendation);
    lines.extend(paragraph("    fix: ", "         ", &fix));
    lines
}

pub(super) fn lines(report: &Report, paint: Paint) -> Vec<String> {
    let all: Vec<Entry<'_>> = entries(report)
        .into_iter()
        .filter(|entry| !entry.main.is_empty())
        .collect();
    if all.is_empty() {
        return Vec::new();
    }
    let mut lines = heading("Findings in code");
    lines.extend(
        all.iter()
            .take(LISTED_RULES)
            .flat_map(|entry| block(entry, report, paint)),
    );
    let left_out = all.len().saturating_sub(LISTED_RULES);
    if let Some(line) = more_rules(left_out) {
        lines.push(String::new());
        lines.push(line);
    }
    lines
}
