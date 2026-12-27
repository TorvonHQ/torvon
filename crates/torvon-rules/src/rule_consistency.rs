//! Checks that compare the fields of one rule with each other.
//!
//! The reader checks each field alone; whether the fields agree is decided here, on the
//! finished rule. The severity of an anti-pattern is deliberately not checked: the table
//! lives in the repository tests, so a rule file cannot move it.

use torvon_cbom::{AssetKind, MaterialType, Pqc};

use crate::anti_pattern::AntiPattern;
use crate::declaration_check::declaration_faults;
use crate::example_path::{convention_fault, ExampleKind};
use crate::family_rule::FamilyRule;
use crate::rule::{Language, Pattern, Rule, Status, Track};
use crate::rule_problem::ProblemKind;

const VARIANTS: &str = "by_algorithm";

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
    found.extend(variant_faults(rule));
    found.extend(import_faults(rule));
    found.extend(material_faults(rule));
    found.extend(declaration_faults(rule));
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
    pairing_fault(rule.track, rule.status)
        .map(|detail| fault("status", ProblemKind::Inconsistent, detail))
        .into_iter()
        .collect()
}

/// Why a track and a status cannot go together, if they cannot.
pub(crate) fn pairing_fault(track: Option<Track>, status: Option<Status>) -> Option<&'static str> {
    let status = status?;
    match track {
        None => Some("a status needs a track"),
        Some(Track::A) if status != Status::Collectable => {
            Some("track A goes with the status collectable")
        }
        Some(Track::B) if status == Status::Collectable => {
            Some("track B goes with a forgeable status")
        }
        Some(_) => None,
    }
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

/// True when a finding of `rule` can be about an RSA, DSA or DH key: the rule names one, only
/// states a size that is joined to its algorithm later, or decides the family by name.
fn may_have_a_banded_key(rule: &Rule) -> bool {
    let named = rule
        .algorithm
        .as_deref()
        .is_some_and(|name| BANDED_ALGORITHMS.contains(&name));
    let by_name = matches!(&rule.family, Some(FamilyRule::ByName(table))
        if table.iter().any(|(family, _)| family.is_sized_by_bits()));
    named || by_name || rule.anti_pattern == Some(AntiPattern::HardcodedKeyLength)
}

fn key_size_faults(rule: &Rule) -> Vec<Fault> {
    let Some(band) = &rule.severity_by_key_size else {
        return Vec::new();
    };
    let sized = matches!(
        rule.pattern,
        Pattern::Query { .. } | Pattern::Declaration { .. }
    );
    let detail = if !sized {
        "needs a query or declaration rule that reads a key size"
    } else if !may_have_a_banded_key(rule) {
        "needs a static algorithm of RSA, DSA or DH, a hardcoded-key-length rule or a family table with one of them"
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
    let marks = mark_faults(rule.pqc, rule.track.is_some(), rule.status.is_some());
    for (field, detail) in marks {
        found.push(fault(field, ProblemKind::Inconsistent, detail));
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

/// Why the pqc mark refuses a track or a status that is set, with the field that is set.
pub(crate) fn mark_faults(
    pqc: Pqc,
    track: bool,
    status: bool,
) -> Vec<(&'static str, &'static str)> {
    let mut found = Vec::new();
    if track && pqc == Pqc::NotFlagged {
        found.push((
            "track",
            "a track needs pqc = vulnerable, post-quantum or hybrid",
        ));
    }
    if status && pqc != Pqc::Vulnerable {
        found.push(("status", "a status needs pqc = vulnerable"));
    }
    found
}

/// True when `expression` has an `@algorithm` capture, not just a capture whose name starts
/// with it. A text check only: strings and comments are not skipped, and the detector confirms
/// the capture on the compiled query when it builds the rule.
fn captures_algorithm(expression: &str) -> bool {
    expression.match_indices("@algorithm").any(|(at, word)| {
        expression[at + word.len()..]
            .chars()
            .next()
            .is_none_or(|next| {
                !(next.is_alphanumeric() || next == '_' || next == '-' || next == '.')
            })
    })
}

/// A material asset names its kind of material, and no other asset does.
fn material_fault(asset: AssetKind, material: Option<MaterialType>) -> Option<&'static str> {
    match (asset, material) {
        (AssetKind::Material, None) => Some("a material asset states its material"),
        (AssetKind::Material, Some(_)) | (_, None) => None,
        (_, Some(_)) => Some("only a material asset states a material"),
    }
}

fn material_faults(rule: &Rule) -> Vec<Fault> {
    material_fault(rule.asset, rule.material)
        .map(|detail| fault("material", ProblemKind::Inconsistent, detail))
        .into_iter()
        .collect()
}

/// Each `by_algorithm` entry, with the rule's value standing in for one it leaves unset, must
/// pass the checks the rule's own values pass.
fn variant_faults(rule: &Rule) -> Vec<Fault> {
    if rule.by_algorithm.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let captures = matches!(&rule.pattern, Pattern::Query { expression, .. }
        if captures_algorithm(expression));
    if !captures {
        let detail = "by_algorithm entries need a query that captures @algorithm";
        found.push(fault(VARIANTS, ProblemKind::Inconsistent, detail));
    }
    for variant in &rule.by_algorithm {
        let track = variant.track.or(rule.track);
        let status = variant.status.or(rule.status);
        if let Some(detail) = pairing_fault(track, status) {
            found.push(fault(VARIANTS, ProblemKind::Inconsistent, detail));
        }
        for (_, detail) in mark_faults(rule.pqc, variant.track.is_some(), variant.status.is_some())
        {
            found.push(fault(VARIANTS, ProblemKind::Inconsistent, detail));
        }
        let asset = variant.asset.unwrap_or(rule.asset);
        if let Some(detail) = material_fault(asset, variant.material.or(rule.material)) {
            found.push(fault(VARIANTS, ProblemKind::Inconsistent, detail));
        }
        if variant.primitive.is_some() && asset != AssetKind::Algorithm {
            let detail = "only an algorithm asset has a primitive";
            found.push(fault(VARIANTS, ProblemKind::BadValue, detail));
        }
    }
    found
}

/// Only a TypeScript or JavaScript rule can require an import.
fn import_faults(rule: &Rule) -> Vec<Fault> {
    if rule.imports.is_empty() || matches!(rule.language, Language::Ts | Language::Js) {
        return Vec::new();
    }
    let detail = "only a TypeScript or JavaScript rule can require an import";
    vec![fault("pattern.imports", ProblemKind::Inconsistent, detail)]
}
