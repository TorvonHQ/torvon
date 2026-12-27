//! One rule with its findings above informational, and how a line names it.

use torvon_cbom::{Context, Pqc, Severity};

use crate::display_text::visible;
use crate::model::{above_informational, FindingView, Group, Report};
use crate::text_layout::{Marker, Paint};

/// A group split by where its findings are.
pub(super) struct Entry<'a> {
    pub(super) group: &'a Group,
    pub(super) main: Vec<&'a FindingView>,
    pub(super) test: Vec<&'a FindingView>,
}

impl<'a> Entry<'a> {
    /// The findings the severity and the order come from: outside tests when there are any.
    pub(super) fn counted(&self) -> &[&'a FindingView] {
        if self.main.is_empty() {
            &self.test
        } else {
            &self.main
        }
    }

    pub(super) fn severity(&self) -> Severity {
        self.counted()
            .iter()
            .map(|finding| finding.severity)
            .min()
            .unwrap_or(self.group.severity)
    }

    fn vulnerable(&self) -> bool {
        self.counted().iter().any(|f| f.pqc == Pqc::Vulnerable)
    }
}

/// The groups with findings above informational, most serious first.
pub(super) fn entries(report: &Report) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry<'_>> = report
        .groups
        .iter()
        .filter_map(|group| {
            let (main, test): (Vec<_>, Vec<_>) = group
                .locations
                .iter()
                .filter_map(|location| report.findings.get(location.finding))
                .filter(|finding| above_informational(finding.severity))
                .partition(|finding| finding.context == Context::Main);
            let empty = main.is_empty() && test.is_empty();
            (!empty).then_some(Entry { group, main, test })
        })
        .collect();
    entries.sort_by_key(|entry| (entry.severity(), !entry.vulnerable()));
    entries
}

/// `  HIGH  Title  (rule-id)`; a rule without a title is named by its id.
pub(super) fn title(entry: &Entry<'_>, report: &Report, paint: Paint) -> String {
    let severity = paint.word(Marker::Severity(entry.severity()));
    let id = visible(&entry.group.rule);
    match report.rule_titles.get(&entry.group.rule) {
        Some(title) => format!("  {severity}  {}  ({id})", visible(title)),
        None => format!("  {severity}  {id}"),
    }
}

/// `file:line`, or the file alone.
pub(super) fn place(finding: &FindingView) -> String {
    let file = visible(&finding.file);
    finding
        .line
        .map_or_else(|| file.clone(), |line| format!("{file}:{line}"))
}

/// The closing line when rules are left out.
pub(super) fn more_rules(left_out: usize) -> Option<String> {
    (left_out > 0).then(|| format!("  and {left_out} more rules, listed by --format html"))
}
