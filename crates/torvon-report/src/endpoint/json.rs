//! The JSON report of an endpoint scan: compact and one final newline.

use serde_json::{json, Map, Value};

use super::certificate_json::certificates;
use super::model::{EndpointFinding, EndpointReport, EndpointView};
use super::EndpointReporter;
use crate::error::ReportError;

/// The JSON report.
#[derive(Debug, Clone, Copy)]
pub struct EndpointJsonReporter;

impl EndpointReporter for EndpointJsonReporter {
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError> {
        let targets: Vec<Value> = report.targets.iter().map(target).collect();
        Ok(format!("{}\n", json!({"targets": targets})))
    }
}

fn finding(found: &EndpointFinding) -> Value {
    json!({"ruleId": found.id, "class": found.class, "severity": found.severity,
           "fix": found.fix, "note": found.note})
}

fn pairs<'a>(entries: impl Iterator<Item = (&'a str, &'a str)>) -> Value {
    let map: Map<String, Value> = entries
        .map(|(name, value)| (name.to_string(), Value::from(value)))
        .collect();
    Value::Object(map)
}

fn terminator(view: &EndpointView) -> Value {
    view.terminator.as_ref().map_or_else(
        || json!({"provider": "unknown", "note": view.unidentified_note}),
        |found| {
            json!({"provider": found.provider, "kind": found.kind, "evidence": found.evidence,
                   "originNotMeasured": found.origin_note.is_some(), "note": found.origin_note})
        },
    )
}

fn target(view: &EndpointView) -> Value {
    let findings: Vec<Value> = view
        .findings
        .iter()
        .chain(&view.certificate_finding)
        .map(finding)
        .collect();
    json!({
        "endpoint": view.endpoint,
        "sni": view.sni,
        "address": view.address,
        "otherAddresses": view.other_addresses,
        "status": view.status,
        "reason": view.reason,
        "groups": pairs(view.groups.iter().map(|(n, v)| (n.as_str(), v.as_str()))),
        "versions": pairs(view.versions.iter().copied()),
        "rsaKeyTransport": view.rsa_key_transport,
        "negotiatedGroup": view.negotiated,
        "clientAuthRequested": view.client_auth_requested,
        "terminator": terminator(view),
        "certificates": certificates(view),
        "validation": {"result": view.validation.0, "reason": view.validation.1},
        "findings": findings,
        "notMeasured": view.not_measured,
    })
}
