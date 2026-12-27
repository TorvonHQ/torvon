//! What `scan repo -v` writes. Paths, extensions, counts and times only.

use std::cmp::Reverse;

use torvon_detect::{PreparedRules, ScanDetail, ScanSummary};

use super::{seconds, Times};
use crate::display_text::visible;

/// The most paths one list names.
const LISTED_PATHS: usize = 20;
/// The most extensions named.
const LISTED_EXTENSIONS: usize = 8;

/// What the lines are written from.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    /// Files the walk offered.
    pub found: usize,
    /// Rules of the catalogue.
    pub rules: usize,
    /// The counts of the scan.
    pub summary: &'a ScanSummary,
    /// What is kept about the files.
    pub detail: &'a ScanDetail,
    /// The rules the scan was prepared with.
    pub prepared: &'a PreparedRules,
    /// The times.
    pub times: Times,
}

/// A line that starts a block: the label, then the text at its column.
fn labelled(label: &str, text: &str) -> String {
    format!("{label:<10}{text}")
}

/// A line that continues a block.
fn continued(text: &str) -> String {
    format!("            {text}")
}

fn counted(number: u64, one: &str, many: &str) -> String {
    let word = if number == 1 { one } else { many };
    format!("{number} {word}")
}

/// `a, b and c`.
fn joined(mut parts: Vec<String>) -> String {
    let last = parts.pop().unwrap_or_default();
    if parts.is_empty() {
        last
    } else {
        format!("{} and {last}", parts.join(", "))
    }
}

fn rules_line(facts: &Facts<'_>) -> String {
    let languages: Vec<&str> = facts
        .prepared
        .languages
        .iter()
        .map(|language| language.as_str())
        .collect();
    let text = if languages.is_empty() {
        "none needed".to_string()
    } else {
        format!(
            "{} of {} prepared for {} in {}",
            facts.prepared.count,
            facts.rules,
            languages.join(", "),
            seconds(facts.times.prepare)
        )
    };
    labelled("rules", &text)
}

fn read_lines(facts: &Facts<'_>) -> Vec<String> {
    let (summary, detail) = (facts.summary, facts.detail);
    let source = u64::from(summary.files_analyzed);
    let mut read = vec![counted(source, "source file", "source files")];
    let others = [
        (
            summary.manifest_files,
            "dependency file",
            "dependency files",
        ),
        (
            summary.config_files,
            "configuration file",
            "configuration files",
        ),
    ];
    for (count, one, many) in others {
        if count > 0 {
            read.push(counted(u64::from(count), one, many));
        }
    }
    let time = seconds(facts.times.read);
    let mut lines = vec![labelled("read", &format!("{} in {time}", joined(read)))];
    let groups = [
        (
            detail.without_candidates,
            "had nothing that a rule looks for",
            "had nothing that a rule looks for",
        ),
        (
            detail.without_findings,
            "was checked and gave no finding",
            "were checked and gave no finding",
        ),
        (detail.with_findings, "has findings", "have findings"),
    ];
    let named = groups.iter().filter(|(count, ..)| *count > 0);
    lines.extend(named.map(|(count, one, many)| continued(&counted(u64::from(*count), one, many))));
    lines
}

/// `and 3 more`, when a list stops short of `total`.
fn more(total: usize, named: usize) -> Option<String> {
    (total > named).then(|| continued(&format!("and {} more", total - named)))
}

fn partial_lines(facts: &Facts<'_>) -> Vec<String> {
    let total = facts.summary.files_with_parse_errors;
    if total == 0 {
        return Vec::new();
    }
    let files = counted(u64::from(total), "file has", "files have");
    let text =
        format!("{files} syntax that could not be read in full; a finding there may be missing");
    let mut lines = vec![labelled("partial", &text)];
    let named = &facts.detail.partial;
    lines.extend(named.iter().map(|path| continued(&visible(path))));
    lines.extend(more(total as usize, named.len()));
    lines
}

fn stopped_lines(summary: &ScanSummary) -> Vec<String> {
    let total = summary.incomplete.len() + summary.incomplete_more as usize;
    if total == 0 {
        return Vec::new();
    }
    let entries = counted(total as u64, "entry was", "entries were");
    let mut lines = vec![labelled(
        "stopped",
        &format!("{entries} not fully analyzed"),
    )];
    let named = summary.incomplete.iter().take(LISTED_PATHS);
    let named: Vec<String> = named
        .map(|e| continued(&format!("{} ({})", visible(&e.file), e.reason.as_str())))
        .collect();
    let rest = more(total, named.len());
    lines.extend(named);
    lines.extend(rest);
    lines
}

/// The unread files by extension, the most frequent first.
fn extensions(facts: &Facts<'_>) -> String {
    let mut counts: Vec<(&String, u32)> = facts
        .detail
        .unread
        .iter()
        .map(|(name, count)| (name, *count))
        .collect();
    counts.sort_by_key(|(_, count)| Reverse(*count));
    let mut parts: Vec<String> = counts
        .iter()
        .take(LISTED_EXTENSIONS)
        .map(|(name, count)| format!("{} {count}", visible(name)))
        .collect();
    if counts.len() > LISTED_EXTENSIONS {
        parts.push(format!("and {} more", counts.len() - LISTED_EXTENSIONS));
    }
    if facts.summary.declaration_files > 0 {
        parts.push(format!(
            "type declarations {}",
            facts.summary.declaration_files
        ));
    }
    parts.join(", ")
}

fn unread_lines(facts: &Facts<'_>) -> Vec<String> {
    let total = u64::from(facts.summary.not_source) + u64::from(facts.summary.declaration_files);
    if total == 0 {
        return Vec::new();
    }
    let files = counted(total, "file", "files");
    vec![
        labelled(
            "not read",
            &format!("{files} of a kind that Scan does not read"),
        ),
        continued(&extensions(facts)),
    ]
}

/// What the walk did not offer, by reason.
fn skipped_line(summary: &ScanSummary) -> Option<String> {
    let total = summary.skipped.total();
    let parts: Vec<String> = summary
        .walker_skip_counts()
        .into_iter()
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    let entries = counted(total, "entry", "entries");
    (total > 0).then(|| labelled("skipped", &format!("{entries}: {}", parts.join(", "))))
}

fn slowest_line(detail: &ScanDetail) -> Option<String> {
    let files: Vec<String> = detail
        .slowest
        .iter()
        .map(|(path, time)| format!("{} {}", visible(path), seconds(*time)))
        .collect();
    (!files.is_empty()).then(|| labelled("slowest", &files.join(", ")))
}

/// The whole block, ready to write.
#[must_use]
pub fn lines(facts: &Facts<'_>) -> Vec<String> {
    let found = counted(facts.found as u64, "file", "files");
    let mut lines = vec![
        labelled(
            "walk",
            &format!("{found} found in {}", seconds(facts.times.walk)),
        ),
        rules_line(facts),
    ];
    lines.extend(read_lines(facts));
    lines.extend(partial_lines(facts));
    lines.extend(stopped_lines(facts.summary));
    lines.extend(unread_lines(facts));
    lines.extend(skipped_line(facts.summary));
    lines.extend(slowest_line(facts.detail));
    lines.push(labelled("total", &seconds(facts.times.total)));
    lines
}

/// The line of a file written under `--out`, which is known only after the block.
#[must_use]
pub fn wrote(name: &str) -> String {
    labelled("wrote", name)
}
