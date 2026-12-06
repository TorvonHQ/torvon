//! Checks that compare the fields of one rule with each other.
//!
//! The reader checks each field alone; whether the fields agree is decided here, on the
//! finished rule. The severity of an anti-pattern is deliberately not checked: the table
//! lives in the repository tests, so a rule file cannot move it.

use torvon_cbom::{AssetKind, Pqc};

use crate::anti_pattern::AntiPattern;
use crate::example_path::{convention_fault, ExampleKind};
use crate::rule::{Pattern, Rule, Status, Track};
use crate::rule_problem::ProblemKind;

/// One disagreement between fields: the field to blame, the class and the words.
pub(crate) struct Fault {
    pub(crate) field: &'static str,
    pub(crate) kind: ProblemKind,
    pub(crate) detail: String,
}

fn fault(field: &'static str, kind: ProblemKind, detail: &str) -> Fault {
    Fault {
        field,
        kind,
        detail: detail.to_string(),
    }
}

/// Every disagreement found in `rule`.
pub(crate) fn faults(rule: &Rule) -> Vec<Fault> {
    let mut found = Vec::new();
    found.extend(example_faults(rule));
    found.extend(track_status_faults(rule));
    found.extend(algorithm_faults(rule));
    found.extend(algorithm_match_faults(rule));
    found.extend(secret_faults(rule));
    found.extend(key_size_faults(rule));
    found.extend(pqc_faults(rule));
    found
}

fn example_faults(rule: &Rule) -> Vec<Fault> {
    let lists = [
        ("positive", &rule.positive, ExampleKind::Positive),
        ("negative", &rule.negative, ExampleKind::Negative),
    ];
    let mut found = Vec::new();
    for (field, examples, kind) in lists {
        for example in examples {
            if let Some(why) =
                convention_fault(example, rule.language, &rule.id, kind, rule.grammar)
            {
                found.push(Fault {
                    field,
                    kind: ProblemKind::BadValue,
                    detail: format!("example does not follow the corpus convention: {why}"),
                });
            }
        }
    }
    found
}

fn track_status_faults(rule: &Rule) -> Vec<Fault> {
    let Some(status) = rule.status else {
        return Vec::new();
    };
    let detail = match rule.track {
        None => "a status needs a track",
        Some(Track::A) if status != Status::Collectable => {
            "track A goes with the status collectable"
        }
        Some(Track::B) if status == Status::Collectable => "track B goes with a forgeable status",
        Some(_) => return Vec::new(),
    };
    vec![fault("status", ProblemKind::Inconsistent, detail)]
}

fn algorithm_faults(rule: &Rule) -> Vec<Fault> {
    let mut found = Vec::new();
    if matches!(rule.pattern, Pattern::Regex { .. }) && rule.algorithm.is_none() {
        found.push(fault(
            "algorithm",
            ProblemKind::MissingField,
            "missing (a regex rule names its algorithm; only a query can capture it)",
        ));
    }
    match (rule.asset, rule.primitive) {
        (AssetKind::Algorithm, None) => found.push(fault(
            "primitive",
            ProblemKind::MissingField,
            "missing (required when asset is algorithm)",
        )),
        (AssetKind::Algorithm, Some(_)) | (_, None) => {}
        (_, Some(_)) => found.push(fault(
            "primitive",
            ProblemKind::BadValue,
            "only an algorithm asset has a primitive",
        )),
    }
    found
}

fn algorithm_match_faults(rule: &Rule) -> Vec<Fault> {
    if rule.algorithm_match.is_none() {
        return Vec::new();
    }
    let detail = if !matches!(rule.pattern, Pattern::Query { .. }) {
        "only a query rule can filter an @algorithm capture"
    } else if rule.redact {
        "a redacted rule captures nothing, so it has no algorithm filter"
    } else {
        return Vec::new();
    };
    vec![fault("algorithm_match", ProblemKind::Inconsistent, detail)]
}

/// A rule is a secret rule when it names a secret anti-pattern or finds a key or certificate.
fn is_secret_rule(rule: &Rule) -> bool {
    rule.anti_pattern.is_some_and(AntiPattern::is_secret)
        || matches!(rule.asset, AssetKind::Key | AssetKind::Certificate)
}

fn secret_faults(rule: &Rule) -> Vec<Fault> {
    let mut found = Vec::new();
    if is_secret_rule(rule) && !rule.redact {
        found.push(fault(
            "redact",
            ProblemKind::Inconsistent,
            "must be true for a rule that finds a key or a certificate",
        ));
    }
    if rule.redact && rule.severity_by_key_size.is_some() {
        found.push(fault(
            "severity_by_key_size",
            ProblemKind::Inconsistent,
            "a redacted rule captures nothing, so it has no size band",
        ));
    }
    if rule.search == crate::rule::SearchScope::Everywhere && !rule.redact {
        found.push(fault(
            "search",
            ProblemKind::Inconsistent,
            "everywhere is allowed only with redact = true",
        ));
    }
    found
}

/// Algorithms whose key size is a single number that the band can judge.
const BANDED_ALGORITHMS: [&str; 3] = ["RSA", "DSA", "DH"];

fn key_size_faults(rule: &Rule) -> Vec<Fault> {
    let Some(band) = &rule.severity_by_key_size else {
        return Vec::new();
    };
    let detail = if !matches!(rule.pattern, Pattern::Query { .. }) {
        "needs a query rule that captures @key_size"
    } else if !rule
        .algorithm
        .as_deref()
        .is_some_and(|name| BANDED_ALGORITHMS.contains(&name))
    {
        "needs a static algorithm of RSA, DSA or DH"
    } else if band.severity == rule.severity {
        "the band's severity must differ from the rule's severity"
    } else {
        return Vec::new();
    };
    vec![fault(
        "severity_by_key_size",
        ProblemKind::Inconsistent,
        detail,
    )]
}

fn pqc_faults(rule: &Rule) -> Vec<Fault> {
    let mut found = Vec::new();
    let vulnerable = rule.pqc == Pqc::Vulnerable;
    if vulnerable && rule.family.is_none() {
        found.push(fault(
            "family",
            ProblemKind::MissingField,
            "missing (required when pqc is vulnerable)",
        ));
    }
    if !vulnerable && rule.family.is_some() {
        found.push(fault(
            "family",
            ProblemKind::Inconsistent,
            "only a vulnerable rule has a family",
        ));
    }
    if !vulnerable && (rule.track.is_some() || rule.status.is_some()) {
        found.push(fault(
            "track",
            ProblemKind::Inconsistent,
            "a track or status needs pqc = vulnerable",
        ));
    }
    if rule.anti_pattern.is_some() && rule.pqc != Pqc::NotFlagged {
        found.push(fault(
            "pqc",
            ProblemKind::Inconsistent,
            "an anti-pattern rule is not-flagged",
        ));
    }
    found
}
