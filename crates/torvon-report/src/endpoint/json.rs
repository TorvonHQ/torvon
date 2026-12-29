//! The JSON report of an endpoint scan: compact and one final newline. The shape is in
//! `schemas/endpoint-v1.schema.json`.

use serde_json::{json, Map, Value};
use torvon_endpoint::{acceptance_text, answer_text, P256Evidence};

use super::certificate_json::certificates;
use super::model::{EndpointFinding, EndpointReport, EndpointView};
use super::EndpointReporter;
use crate::display_text::visible;
use crate::error::ReportError;

/// The `schema` number of the document, independent of the findings number. A removal or a
/// change of meaning is a new number.
const SCHEMA_NUMBER: u32 = 1;
/// The address of the schema of this number. Nothing fetches it.
const SCHEMA_ADDRESS: &str = "https://docs.torvon.io/schemas/endpoint/v1.json";

/// The JSON report.
#[derive(Debug, Clone, Copy)]
pub struct EndpointJsonReporter;

impl EndpointReporter for EndpointJsonReporter {
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError> {
        let targets: Vec<Value> = report.targets.iter().map(target).collect();
        let document = json!({
            "$schema": SCHEMA_ADDRESS,
            "schema": SCHEMA_NUMBER,
            "targets": targets,
            "tool": visible(&report.run.tool),
        });
        Ok(format!("{document}\n"))
    }
}

fn finding(found: &EndpointFinding) -> Value {
    json!({"ruleId": found.id, "class": found.class, "severity": found.severity.as_str(),
           "fix": found.fix, "note": found.note})
}

fn pairs<'a>(entries: impl Iterator<Item = (&'a str, String)>) -> Value {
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
    let findings: Vec<Value> = view.findings.iter().map(finding).collect();
    json!({
        "endpoint": view.endpoint,
        "sni": view.sni,
        "address": view.address,
        "otherAddresses": view.other_addresses,
        "status": view.status,
        "reason": view.reason,
        "groups": pairs(view.groups.iter().map(|g| (g.name.as_str(), answer_text(g.answer)))),
        "versions": pairs(view.versions.iter().map(|(n, v)| (*n, acceptance_text(*v).to_string()))),
        "rsaKeyTransport": acceptance_text(view.rsa_key_transport),
        "negotiatedGroup": view.negotiated,
        "clientAuthRequested": view.client_auth_requested,
        "terminator": terminator(view),
        "certificates": certificates(view),
        "publicTrust": view.ca.as_ref().map(|ca| ca.public_trust.as_str()),
        "p256Ca": view.ca.as_ref().map(|ca| ca.result.as_str()),
        "p256CaEvidence": view.ca.as_ref().and_then(|ca| ca.evidence).map(P256Evidence::as_str),
        "validation": {"result": view.validation.0, "reason": view.validation.1},
        "findings": findings,
        "notMeasured": view.not_measured,
    })
}
