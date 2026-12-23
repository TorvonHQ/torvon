//! One finding as a SARIF result.

use serde_json::{json, Map, Value};
use torvon_cbom::{Pqc, Severity};

use super::uri::percent_encoded;
use crate::display_text::visible;
use crate::model::FindingView;

/// The SARIF level of a severity; the original name stays in the result's properties.
pub(super) const fn level(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low | Severity::Informational => "note",
    }
}

pub(super) fn location(file: &str, line: Option<u32>) -> Value {
    json!({ "physicalLocation": {
        "artifactLocation": { "uri": percent_encoded(file) },
        // Code scanning needs a line; an entry with no known line points to the first.
        "region": { "startLine": line.unwrap_or(1) },
    } })
}

fn properties(finding: &FindingView) -> Value {
    let mut properties = Map::new();
    properties.insert("severity".to_string(), json!(finding.severity.as_str()));
    properties.insert("context".to_string(), json!(finding.context.as_str()));
    properties.insert("asset".to_string(), json!(finding.asset.as_str()));
    properties.insert("primitive".to_string(), json!(finding.primitive.as_str()));
    if let Some(size) = finding.key_size {
        properties.insert("key_size".to_string(), json!(size));
    }
    properties.insert("pqc".to_string(), json!(finding.pqc.as_str()));
    if let Some(family) = finding.family {
        properties.insert("family".to_string(), json!(family.as_str()));
    }
    if let Some(tag) = tag(finding.pqc) {
        properties.insert("tags".to_string(), json!([tag]));
    }
    Value::Object(properties)
}

/// The tag a viewer can filter on; none for a finding that is not marked.
const fn tag(pqc: Pqc) -> Option<&'static str> {
    match pqc {
        Pqc::Vulnerable => Some("pqc-vulnerable"),
        Pqc::PostQuantum => Some("post-quantum"),
        Pqc::Hybrid => Some("pqc-hybrid"),
        Pqc::NotFlagged => None,
    }
}

/// SARIF assigns a single title and security score to each rule id. A hybrid
/// inventory note must not inherit the standalone curve's alert descriptor.
pub(super) fn rule_id(finding: &FindingView) -> &str {
    match (finding.rule.as_str(), finding.pqc) {
        ("elliptic-curve-js", Pqc::Hybrid) => "elliptic-curve-hybrid-js",
        ("elliptic-curve-ts", Pqc::Hybrid) => "elliptic-curve-hybrid-ts",
        (id, _) => id,
    }
}

pub(super) fn result(finding: &FindingView) -> Value {
    json!({
        "ruleId": visible(rule_id(finding)),
        "level": level(finding.severity),
        "message": { "text": format!(
            "{}: {}",
            visible(&finding.algorithm),
            visible(&finding.recommendation)
        ) },
        "locations": [location(&finding.file, finding.line)],
        "properties": properties(finding),
    })
}
