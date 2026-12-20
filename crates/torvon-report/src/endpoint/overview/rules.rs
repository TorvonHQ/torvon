//! The findings of all targets grouped by rule.

use crate::endpoint::model::{EndpointFinding, EndpointView};

/// A rule and the targets it applies to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSummary<'a> {
    /// The finding, as the first of its targets has it.
    pub finding: &'a EndpointFinding,
    /// The targets, in report order.
    pub targets: Vec<String>,
}

/// Each rule that applies, once, the most severe first.
pub fn rules<'a>(ordered: &[&'a EndpointView]) -> Vec<RuleSummary<'a>> {
    let mut rules: Vec<RuleSummary<'a>> = Vec::new();
    for view in ordered {
        let target = view.label.clone();
        for finding in &view.findings {
            match rules.iter_mut().find(|rule| rule.finding.id == finding.id) {
                Some(rule) => rule.targets.push(target.clone()),
                None => rules.push(RuleSummary {
                    finding,
                    targets: vec![target.clone()],
                }),
            }
        }
    }
    rules.sort_by_key(|rule| (rule.finding.severity, rule.finding.rank));
    rules
}
