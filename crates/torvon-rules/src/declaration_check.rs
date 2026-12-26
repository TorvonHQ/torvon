//! Checks of declaration rules: the fields of one rule against its pattern, and the names that
//! rules, declarations and policies share across files.

use std::collections::{HashMap, HashSet};

use torvon_cbom::AssetKind;

use crate::declaration::Declaration;
use crate::rule::{Language, Pattern, Rule};
use crate::rule_consistency::{mark_faults, pairing_fault, Fault};
use crate::rule_declaration::{DeclarationPattern, Mapping};
use crate::rule_problem::{ProblemKind, RuleProblem};
use crate::tls_policy::TlsPolicy;

const PATTERN: &str = "pattern";

fn fault(field: &'static str, detail: &str) -> Fault {
    Fault {
        field,
        kind: ProblemKind::Inconsistent,
        detail: detail.to_string(),
    }
}

/// Every disagreement between a declaration rule and its pattern.
pub(crate) fn declaration_faults(rule: &Rule) -> Vec<Fault> {
    let Pattern::Declaration { select, .. } = &rule.pattern else {
        return Vec::new();
    };
    let mut found = Vec::new();
    if rule.language != Language::Terraform {
        found.push(fault(PATTERN, "only a Terraform rule can be a declaration"));
    }
    match select {
        DeclarationPattern::Unresolved => {
            if rule.algorithm.is_none() {
                found.push(fault("algorithm", "an unresolved rule names its algorithm"));
            }
            return found;
        }
        DeclarationPattern::Policy { .. } => {
            if rule.asset != AssetKind::Protocol {
                found.push(fault("asset", "a policy rule finds a protocol"));
            }
        }
        DeclarationPattern::Values(mappings) => found.extend(value_faults(rule, mappings)),
    }
    if rule.algorithm.is_some() {
        found.push(fault("algorithm", "the algorithm comes from the pattern"));
    }
    found
}

/// Each value, for each usage, must pass the track and status checks of a rule.
fn value_faults(rule: &Rule, mappings: &[Mapping]) -> Vec<Fault> {
    let mut found = Vec::new();
    if rule.asset != AssetKind::Algorithm {
        found.push(fault("asset", "a value rule finds an algorithm"));
    }
    let entries = mappings.iter().flat_map(|mapping| &mapping.values);
    for entry in entries {
        let outcomes = entry.on_usage.iter().map(|o| (o.track, o.status));
        for (track, status) in outcomes.chain([(entry.track, entry.status)]) {
            let (track, status) = (track.or(rule.track), status.or(rule.status));
            if let Some(detail) = pairing_fault(track, status) {
                found.push(fault(PATTERN, detail));
            }
            for (_, detail) in mark_faults(rule.pqc, track.is_some(), status.is_some()) {
                found.push(fault(PATTERN, detail));
            }
        }
    }
    found
}

/// Problems between entries: a repeated declaration id or policy name, a rule that names a
/// declaration that does not exist, and a mapping over two providers.
pub(crate) fn reference_faults(
    rules: &[(String, Rule)],
    declarations: &[(String, Declaration)],
    policies: &[(String, TlsPolicy)],
) -> Vec<RuleProblem> {
    let mut problems = Vec::new();
    let mut providers: HashMap<&str, &str> = HashMap::new();
    for (source, found) in declarations {
        if providers.insert(&found.id, &found.provider).is_some() {
            let kind = ProblemKind::DuplicateId;
            let detail = "duplicated declaration".to_string();
            problems.push(RuleProblem::new(
                source,
                &found.id,
                Some("id"),
                kind,
                detail,
            ));
        }
    }
    let mut names = HashSet::new();
    for (source, found) in policies {
        if !names.insert((&found.provider, &found.name)) {
            let kind = ProblemKind::DuplicateId;
            let detail = "duplicated policy name".to_string();
            problems.push(RuleProblem::new(
                source,
                &found.name,
                Some("name"),
                kind,
                detail,
            ));
        }
    }
    for (source, rule) in rules {
        problems.extend(unknown_and_mixed(source, rule, &providers));
    }
    problems
}

fn unknown_and_mixed(
    source: &str,
    rule: &Rule,
    providers: &HashMap<&str, &str>,
) -> Vec<RuleProblem> {
    let Pattern::Declaration { select, .. } = &rule.pattern else {
        return Vec::new();
    };
    let problem = |detail: String| {
        let kind = ProblemKind::BadValue;
        RuleProblem::new(source, &rule.id, Some("pattern.declarations"), kind, detail)
    };
    let groups: Vec<&[String]> = match select {
        DeclarationPattern::Values(mappings) => {
            mappings.iter().map(|m| m.declarations.as_slice()).collect()
        }
        DeclarationPattern::Policy { declarations, .. } => vec![declarations.as_slice()],
        DeclarationPattern::Unresolved => Vec::new(),
    };
    let mut problems = Vec::new();
    for ids in &groups {
        for id in *ids {
            if !providers.contains_key(id.as_str()) {
                problems.push(problem(format!("unknown declaration {id}")));
            }
        }
    }
    if matches!(select, DeclarationPattern::Values(_)) {
        let mixed = groups.iter().any(|ids| {
            let found: HashSet<_> = ids
                .iter()
                .filter_map(|id| providers.get(id.as_str()))
                .collect();
            found.len() > 1
        });
        if mixed {
            problems.push(problem("a mapping is of one provider".to_string()));
        }
    }
    problems
}
