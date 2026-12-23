//! Classify the curve in a JS or TS hybrid KEM without changing standalone
//! uses of the same curve, even when both objects are on the same line.

use std::collections::BTreeMap;
use std::sync::Arc;

use torvon_cbom::{Pqc, Primitive};
use torvon_rules::{Rule, Severity, Track};
use tree_sitter::Node;

use super::found::RawFinding;
use super::value_resolver::{resolve_text, Constants};

/// One curve rule per language. Share its inventory variant within this file,
/// and avoid walking a wide object again for repeated curve properties.
#[derive(Default)]
pub(super) struct HybridKems {
    inventory: Option<Arc<Rule>>,
    matches: BTreeMap<(usize, &'static str), bool>,
}

impl HybridKems {
    pub(super) fn classify(
        &mut self,
        finding: &mut RawFinding,
        value: Node<'_>,
        source: &[u8],
        constants: &Constants<'_>,
    ) {
        if !matches!(
            finding.rule.id.as_str(),
            "elliptic-curve-js" | "elliptic-curve-ts"
        ) {
            return;
        }
        let hybrid = match finding.algorithm.to_ascii_uppercase().as_str() {
            "P-256" => "MLKEM768-P256",
            "P-384" => "MLKEM1024-P384",
            "X25519" => "MLKEM768-X25519",
            _ => return,
        };
        let Some(object) = value
            .parent()
            .filter(|n| n.kind() == "pair")
            .and_then(|n| n.parent())
            .filter(|n| n.kind() == "object")
        else {
            return;
        };
        let matched = self
            .matches
            .entry((object.id(), hybrid))
            .or_insert_with(|| has_kem(object, hybrid, source, constants));
        if *matched {
            let rule = self
                .inventory
                .get_or_insert_with(|| inventory_rule(&finding.rule));
            finding.rule = Arc::clone(rule);
            finding.family = None;
            finding.track = rule.track;
            finding.status = rule.status;
            finding.primitive = rule.primitive;
        }
    }
}

fn inventory_rule(curve: &Rule) -> Arc<Rule> {
    Arc::new(Rule {
        pqc: Pqc::Hybrid,
        severity: Severity::Info,
        primitive: Some(Primitive::Kem),
        track: Some(Track::A),
        family: None,
        status: None,
        title: None,
        recommendation: "The named curve is the classical component of a hybrid KEM.".to_owned(),
        ..curve.clone()
    })
}

fn has_kem(object: Node<'_>, hybrid: &str, source: &[u8], constants: &Constants<'_>) -> bool {
    let mut cursor = object.walk();
    let mut matched = false;
    for pair in object
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "pair")
    {
        let Some(key) = pair
            .child_by_field_name("key")
            .and_then(|n| resolve_text(n, source, constants))
        else {
            continue;
        };
        if !matches!(
            key.as_str(),
            "kemPqKeyType" | "kem" | "name" | "algorithm" | "keyType"
        ) {
            continue;
        }
        let Some(value) = pair
            .child_by_field_name("value")
            .and_then(|n| resolve_text(n, source, constants))
        else {
            continue;
        };
        match value.to_ascii_lowercase().as_str() {
            "ecdsa" | "eddsa" => return false,
            "ml-kem-512" | "ml-kem-768" | "ml-kem-1024" => matched = true,
            _ if value.eq_ignore_ascii_case(hybrid) => matched = true,
            _ => {}
        }
    }
    matched
}
