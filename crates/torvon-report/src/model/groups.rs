//! Findings grouped by rule and recommendation, so one text covers every place it applies to.

use std::collections::HashMap;

use torvon_cbom::{Context, Family, Pqc, Severity};

use super::findings::FindingView;

/// One place a rule fired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupLocation {
    /// Path relative to the scanned root.
    pub file: String,
    /// Line, 1-based, when known.
    pub line: Option<u32>,
    /// Production code or test code.
    pub context: Context,
    /// Position of its finding in the report list.
    pub finding: usize,
}

/// The findings of one rule that have the same recommendation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Identifier of the rule.
    pub rule: String,
    /// The most serious severity among its findings (a key-size band can lower one).
    pub severity: Severity,
    /// Language identifier of the rule.
    pub language: String,
    /// The recommendation of its findings.
    pub recommendation: String,
    /// Post-quantum classification of the rule.
    pub pqc: Pqc,
    /// The families of its vulnerable findings, without repeats, in a fixed order.
    pub families: Vec<Family>,
    /// Number of locations.
    pub count: usize,
    /// Every location, in report order.
    pub locations: Vec<GroupLocation>,
}

/// Groups in the order of each group's first location in `findings`, which must be in report
/// order.
pub(super) fn group(findings: &[FindingView]) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut index: HashMap<(&str, &str), usize> = HashMap::new();
    for (position, finding) in findings.iter().enumerate() {
        let key = (finding.rule.as_str(), finding.recommendation.as_str());
        let slot = *index.entry(key).or_insert_with(|| {
            groups.push(Group {
                rule: finding.rule.clone(),
                severity: finding.severity,
                language: finding.language.clone(),
                recommendation: finding.recommendation.clone(),
                pqc: finding.pqc,
                families: Vec::new(),
                count: 0,
                locations: Vec::new(),
            });
            groups.len() - 1
        });
        let target = &mut groups[slot];
        target.severity = target.severity.min(finding.severity);
        target.count += 1;
        if let Some(family) = finding.family {
            if let Err(at) = target.families.binary_search(&family) {
                target.families.insert(at, family);
            }
        }
        target.locations.push(GroupLocation {
            file: finding.file.clone(),
            line: finding.line,
            context: finding.context,
            finding: position,
        });
    }
    groups
}
