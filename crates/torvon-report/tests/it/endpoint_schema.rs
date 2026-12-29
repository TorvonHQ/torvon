//! The endpoint schema against the reports and against the values the code can write.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::iter::successors;

use serde_json::Value;
use torvon_cbom::Severity;
use torvon_endpoint::{
    acceptance_text, answer_text, Acceptance, Behaviour, ChainValidation, GroupAnswer,
    P256Evidence, P256Result, ProbeResult, PublicTrust, TargetStatus, TerminatorKind,
    ValidationFailure,
};
use torvon_report::{EndpointJsonReporter, EndpointReporter};

use crate::endpoint_fixture::{report_of, result, rich_results};
use crate::schema_check::{closing_keywords, id_of, published_errors, strict_errors, unlisted};

const SCHEMA: &str = include_str!("../../schemas/endpoint-v1.schema.json");
const GOLDEN: &str = include_str!("../golden/endpoint/report.json");
const ADDRESS: &str = "https://docs.torvon.io/schemas/endpoint/v1.json";

fn rendered(results: &[ProbeResult]) -> Value {
    let text = EndpointJsonReporter
        .render(&report_of(results))
        .expect("renders");
    serde_json::from_str(&text).expect("JSON")
}

#[test]
fn every_endpoint_report_passes_the_schema() {
    let refused = result(
        "d.example",
        TargetStatus::Refused,
        "the connection was refused",
    );
    let documents = [
        serde_json::from_str(GOLDEN).expect("JSON"),
        rendered(&rich_results()),
        rendered(&[refused]),
        rendered(&[]),
    ];
    for document in documents {
        let none = Vec::<String>::new();
        assert_eq!(published_errors(SCHEMA, &document), none);
        assert_eq!(strict_errors(SCHEMA, &document), none);
    }
}

#[test]
fn the_top_level_names_the_schema_and_the_tool() {
    let document = rendered(&[]);
    assert_eq!(document["$schema"], ADDRESS);
    assert_eq!(id_of(SCHEMA), ADDRESS);
    assert_eq!(document["schema"], 1);
    assert_eq!(document["tool"], "torvon 0.0.0 (REV) cyclonedx-1.6 rules-0");
}

#[test]
fn group_names_versions_and_rule_ids_are_not_closed() {
    let mut document = rendered(&rich_results());
    let target = &mut document["targets"][0];
    target["groups"]["NewGroup"] = Value::from("accepted");
    target["versions"]["TLS 9.9"] = Value::from("accepted");
    target["findings"][0]["ruleId"] = Value::from("kx-new-rule");
    assert_eq!(strict_errors(SCHEMA, &document), Vec::<String>::new());
}

#[test]
fn an_unknown_field_passes_the_published_schema_only() {
    let mut document = rendered(&rich_results());
    document["targets"][0]["added"] = Value::Bool(true);
    assert_eq!(published_errors(SCHEMA, &document), Vec::<String>::new());
    assert!(!strict_errors(SCHEMA, &document).is_empty());
}

#[test]
fn the_published_schema_closes_nothing() {
    assert_eq!(closing_keywords(SCHEMA), Vec::<String>::new());
}

fn assert_listed(pointer: &str, values: &[&str]) {
    let missing = unlisted(SCHEMA, pointer, values.iter().copied());
    assert_eq!(missing, Vec::<String>::new(), "{pointer}");
}

// Each `next_` function matches every variant, so a new one stops the build until it is added.
fn next_status(status: TargetStatus) -> Option<TargetStatus> {
    use TargetStatus::{Invalid, Ok, Refused, Timeout, TlsError, Unreachable};
    match status {
        Ok => Some(Unreachable),
        Unreachable => Some(Refused),
        Refused => Some(Timeout),
        Timeout => Some(TlsError),
        TlsError => Some(Invalid),
        Invalid => None,
    }
}

fn next_behaviour(behaviour: Behaviour) -> Option<Behaviour> {
    use Behaviour::{Alert, Closed, OlderVersion, Reset, Timeout};
    match behaviour {
        Alert => Some(Closed),
        Closed => Some(Reset),
        Reset => Some(Timeout),
        Timeout => Some(OlderVersion),
        OlderVersion => None,
    }
}

fn next_validation(validation: &ChainValidation) -> Option<ChainValidation> {
    use ChainValidation::{Invalid, NotRun, NotVerifiable, Valid};
    match validation {
        Valid => Some(Invalid(ValidationFailure::Other)),
        Invalid(_) => Some(NotVerifiable("")),
        NotVerifiable(_) => Some(NotRun),
        NotRun => None,
    }
}

fn next_kind(kind: TerminatorKind) -> Option<TerminatorKind> {
    use TerminatorKind::{Cdn, CloudLoadBalancer, ReverseProxy};
    match kind {
        Cdn => Some(ReverseProxy),
        ReverseProxy => Some(CloudLoadBalancer),
        CloudLoadBalancer => None,
    }
}

fn next_trust(trust: PublicTrust) -> Option<PublicTrust> {
    use PublicTrust::{Indicated, NotIndicated};
    match trust {
        Indicated => Some(NotIndicated),
        NotIndicated => None,
    }
}

fn next_p256(result: P256Result) -> Option<P256Result> {
    use P256Result::{Issuer, NotFound, NotMeasured, UpperCa};
    match result {
        Issuer => Some(UpperCa),
        UpperCa => Some(NotFound),
        NotFound => Some(NotMeasured),
        NotMeasured => None,
    }
}

fn next_evidence(evidence: P256Evidence) -> Option<P256Evidence> {
    use P256Evidence::{Certificate, SignatureAlgorithm};
    match evidence {
        Certificate => Some(SignatureAlgorithm),
        SignatureAlgorithm => None,
    }
}

#[test]
fn every_ca_key_value_the_code_can_write_is_listed() {
    let target = "/$defs/target/properties";
    let trusts: Vec<&str> = successors(Some(PublicTrust::Indicated), |t| next_trust(*t))
        .map(PublicTrust::as_str)
        .collect();
    assert_listed(&format!("{target}/publicTrust"), &trusts);
    let results: Vec<&str> = successors(Some(P256Result::Issuer), |r| next_p256(*r))
        .map(P256Result::as_str)
        .collect();
    assert_listed(&format!("{target}/p256Ca"), &results);
    let evidences: Vec<&str> = successors(Some(P256Evidence::Certificate), |e| next_evidence(*e))
        .map(P256Evidence::as_str)
        .collect();
    assert_listed(&format!("{target}/p256CaEvidence"), &evidences);
}

#[test]
fn every_value_the_code_can_write_is_listed() {
    let target = "/$defs/target/properties";
    let statuses: Vec<&str> = successors(Some(TargetStatus::Ok), |s| next_status(*s))
        .map(TargetStatus::as_str)
        .collect();
    assert_listed(&format!("{target}/status"), &statuses);
    let severities: Vec<&str> = Severity::ALL.iter().map(|s| s.as_str()).collect();
    assert_listed("/$defs/finding/properties/severity", &severities);
    let acceptances = [
        Acceptance::Accepted,
        Acceptance::NotAccepted,
        Acceptance::NotMeasured(""),
    ]
    .map(acceptance_text);
    assert_listed("/$defs/acceptance", &acceptances);
    let answers: Vec<String> = successors(Some(Behaviour::Alert), |b| next_behaviour(*b))
        .map(GroupAnswer::NotAccepted)
        .chain([GroupAnswer::Accepted, GroupAnswer::NotMeasured("")])
        .map(answer_text)
        .collect();
    let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
    assert_listed(&format!("{target}/groups/additionalProperties"), &answers);
    let verdicts: Vec<&str> = successors(Some(ChainValidation::Valid), next_validation)
        .map(ChainValidation::as_str)
        .collect();
    assert_listed(&format!("{target}/validation/properties/result"), &verdicts);
    let kinds: Vec<&str> = successors(Some(TerminatorKind::Cdn), |k| next_kind(*k))
        .map(TerminatorKind::as_str)
        .collect();
    assert_listed("/$defs/terminator/properties/kind", &kinds);
}
