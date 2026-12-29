//! Fixed probe results for the endpoint report tests. Reserved names and addresses only.

use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, not_probed, parse_target, Acceptance, Behaviour,
    CertificateInfo, ChainPath, ChainStep, ChainValidation, GroupAnswer, P256Ca, P256Result,
    ProbeKind, ProbeResult, PublicTrust, TargetOrigin, TargetStatus, Terminator, TerminatorKind,
    ValidationFailure,
};
use torvon_report::{EndpointReport, RunFacts};

pub const LONG_HOST: &str = "a-very-long-host-name-used-to-check-wrapping.service.internal.example";

pub fn result(host: &str, status: TargetStatus, reason: &'static str) -> ProbeResult {
    let table = builtin_groups().expect("groups");
    let target = parse_target(host, TargetOrigin::Argument(0)).expect("a target");
    not_probed(&table, target, status, reason)
}

pub fn measured(host: &str, accepted: &[&str]) -> ProbeResult {
    let mut result = result(host, TargetStatus::Ok, "the target was measured");
    result.address = Some("192.0.2.1".parse().expect("an address"));
    result.groups = builtin_groups()
        .expect("groups")
        .groups()
        .iter()
        .map(|group| {
            let answer = if group.probe == ProbeKind::Never {
                GroupAnswer::NotMeasured("later")
            } else if accepted.contains(&group.name.as_str()) {
                GroupAnswer::Accepted
            } else {
                GroupAnswer::NotAccepted(Behaviour::Alert)
            };
            (group.name.clone(), answer)
        })
        .collect();
    result.versions = vec![("TLS 1.3", Acceptance::Accepted)];
    result.default_negotiated = accepted.first().map(|g| (*g).to_string());
    result
}

/// A measured target where every version and RSA key transport got an answer.
pub fn answered(host: &str, accepted: &[&str]) -> ProbeResult {
    let mut result = measured(host, accepted);
    result.versions = vec![
        ("TLS 1.0", Acceptance::NotAccepted),
        ("TLS 1.1", Acceptance::NotAccepted),
        ("TLS 1.2", Acceptance::Accepted),
        ("TLS 1.3", Acceptance::Accepted),
    ];
    result.rsa_key_transport = Acceptance::NotAccepted;
    result.validation = ChainValidation::Valid;
    result
        .not_measured
        .retain(|check| !check.starts_with("TLS 1."));
    result
}

pub fn certificate(position: usize, subject: &str, issuer: &str) -> CertificateInfo {
    CertificateInfo {
        position,
        subject: format!("CN={subject}"),
        issuer: format!("CN={issuer}"),
        issuer_name: issuer.to_string(),
        key_algorithm: "rsa".to_string(),
        key_bits: Some(2048),
        curve: None,
        dns_names: vec!["san-only.example".to_string()],
        signature_algorithm: "rsa-pkcs1-sha256".to_string(),
        not_before: "2026-01-02T00:00:00Z".to_string(),
        not_after: "2027-03-04T00:00:00Z".to_string(),
        sha256: if position == 0 { "ab" } else { "cd" }.repeat(32),
    }
}

/// One certificate of a path.
pub fn step(position: usize, signs_leaf: bool, signer_sent: bool) -> ChainStep {
    ChainStep {
        position,
        signs_leaf,
        self_issued: false,
        signer_sent,
    }
}

pub fn with_chain(mut result: ProbeResult) -> ProbeResult {
    result.chain = vec![certificate(0, "b.example", "Example CA")];
    result.validation = ChainValidation::Invalid(ValidationFailure::UntrustedIssuer);
    result.chain_path = ChainPath {
        steps: vec![step(0, false, false)],
    };
    result.public_trust = PublicTrust::Indicated;
    result.p256_ca = P256Ca {
        result: P256Result::NotFound,
        evidence: None,
    };
    result.terminator = Terminator::Recognized {
        provider: "Vercel".to_string(),
        kind: TerminatorKind::Cdn,
        evidence: vec!["vercel-san".to_string()],
    };
    result
}

/// Targets that exercise every part of the text and HTML layouts, in scan order.
pub fn rich_results() -> Vec<ProbeResult> {
    let hybrid = answered("a.example", &["X25519MLKEM768", "X25519"]);

    let mut worst = with_chain(answered("b.example", &["X25519"]));
    worst.rsa_key_transport = Acceptance::Accepted;
    worst.versions[0] = ("TLS 1.0", Acceptance::Accepted);
    worst
        .chain
        .push(certificate(1, "Example CA", "Example Root"));
    worst.chain_path = ChainPath {
        steps: vec![step(0, false, true), step(1, true, false)],
    };
    worst.client_auth_requested = true;

    let mut partial = answered("c.example", &["X25519"]);
    for (name, answer) in &mut partial.groups {
        if name == "secp384r1" {
            *answer = GroupAnswer::NotAccepted(Behaviour::Reset);
        }
    }

    let every_group = [
        "X25519MLKEM768",
        "SecP256r1MLKEM768",
        "SecP384r1MLKEM1024",
        "MLKEM768",
        "MLKEM1024",
        "X25519",
        "secp256r1",
        "secp384r1",
    ];
    let long = answered(LONG_HOST, &every_group);

    let failed = result(
        "d.example",
        TargetStatus::Refused,
        "the connection was refused",
    );
    vec![hybrid, worst, partial, long, failed]
}

pub fn run_facts() -> RunFacts {
    RunFacts {
        tool_version: "0.0.0",
        tool: "torvon 0.0.0 (REV) cyclonedx-1.6 rules-0".to_string(),
        timestamp: Some("2023-11-14T22:13:20Z".to_string()),
        exit_code: 1,
        fail_on: "high",
        strict_failed: false,
    }
}

pub fn report_of(results: &[ProbeResult]) -> EndpointReport {
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    EndpointReport::build(results, &table, &taxonomy, run_facts())
}
