//! The informational algorithms found, each with where it was first seen, and the libraries
//! declared in dependency files.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use torvon_cbom::{Context, Pqc};

use super::entry::place;
use super::shown_name;
use crate::display_text::visible;
use crate::model::{above_informational, FindingView, Report};
use crate::text_layout::{heading, wrapped};

/// The most names listed in one group, and the most libraries.
const LISTED: usize = 10;

/// The findings listed under one name, in the order they are kept.
type Names<'a> = BTreeMap<String, Vec<&'a FindingView>>;

/// The informational names: post-quantum and hybrid ones, then the others.
fn algorithms(report: &Report) -> (Names<'_>, Names<'_>) {
    let mut post_quantum = Names::new();
    let mut others = Names::new();
    for finding in &report.findings {
        if above_informational(finding.severity) {
            continue;
        }
        let names = match finding.pqc {
            Pqc::PostQuantum | Pqc::Hybrid => &mut post_quantum,
            Pqc::Vulnerable | Pqc::NotFlagged => &mut others,
        };
        names
            .entry(shown_name::of(finding))
            .or_default()
            .push(finding);
    }
    (post_quantum, others)
}

/// Code before tests, then by path and line.
fn position(finding: &FindingView) -> (bool, &str, Option<u32>) {
    (
        finding.context != Context::Main,
        &finding.file,
        finding.line,
    )
}

/// `label`, then `name  file:line  + 2 more` for each name, the most used first.
fn group(label: &str, names: Names<'_>) -> Vec<String> {
    let mut names: Vec<(String, Vec<&FindingView>)> = names.into_iter().collect();
    if names.is_empty() {
        return Vec::new();
    }
    names.sort_by_key(|(_, found)| Reverse(found.len()));
    let listed = names.iter().take(LISTED);
    let width = listed.clone().map(|(name, _)| name.chars().count()).max();
    let width = width.unwrap_or(0);
    let mut lines = vec![label.to_string()];
    lines.extend(listed.filter_map(|(name, found)| {
        let first = found.iter().min_by_key(|finding| position(finding))?;
        let more = match found.len() - 1 {
            0 => String::new(),
            count => format!("  + {count} more"),
        };
        Some(format!("    {name:width$}  {}{more}", place(first)))
    }));
    lines.extend(left_out(names.len()));
    lines
}

/// The line that counts what a group leaves out.
fn left_out(total: usize) -> Option<String> {
    let more = total.checked_sub(LISTED).filter(|more| *more > 0)?;
    Some(format!("    and {more} more, listed by --format html"))
}

/// Each library and version once.
fn libraries(report: &Report) -> Vec<String> {
    let found: BTreeSet<String> = report
        .libraries
        .iter()
        .map(|library| {
            let name = visible(&library.package);
            library.version.as_deref().map_or_else(
                || name.clone(),
                |version| format!("{name} {}", visible(version)),
            )
        })
        .collect();
    found.into_iter().collect()
}

pub(super) fn lines(report: &Report) -> Vec<String> {
    let (post_quantum, others) = algorithms(report);
    let mut body = group("  pq or hybrid:", post_quantum);
    body.extend(group("  also in use:", others));
    let mut libraries = libraries(report);
    let declared = libraries.len();
    libraries.truncate(LISTED);
    if !libraries.is_empty() {
        body.extend(wrapped("  declared:     ", &libraries, false));
        body.extend(left_out(declared));
    }
    if body.is_empty() {
        return body;
    }
    let mut lines = heading("Inventory");
    lines.extend(body);
    lines
}
