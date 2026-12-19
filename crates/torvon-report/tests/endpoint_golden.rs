//! The endpoint text, JSON and HTML reports against their golden files. `TORVON_BLESS=1` rewrites them;
//! review the diff by hand.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::path::Path;

use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, not_probed, parse_target, Acceptance, Behaviour,
    CertificateInfo, ChainValidation, GroupAnswer, ProbeResult, TargetOrigin, TargetStatus,
    Terminator, TerminatorKind, ValidationFailure,
};
use torvon_report::{
    EndpointHtmlReporter, EndpointJsonReporter, EndpointReport, EndpointReporter,
    EndpointTextReporter,
};

fn result(host: &str, status: TargetStatus, reason: &'static str) -> ProbeResult {
    let table = builtin_groups().expect("groups");
    let target = parse_target(host, TargetOrigin::Argument(0)).expect("a target");
    not_probed(&table, target, status, reason)
}

fn measured(host: &str, accepted: &[&str]) -> ProbeResult {
    let mut result = result(host, TargetStatus::Ok, "the target was measured");
    result.address = Some("192.0.2.1".parse().expect("an address"));
    result.groups = builtin_groups()
        .expect("groups")
        .groups()
        .iter()
        .map(|group| {
            let answer = if group.probe == torvon_endpoint::ProbeKind::Never {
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

fn with_chain(mut result: ProbeResult) -> ProbeResult {
    result.chain = vec![CertificateInfo {
        position: 0,
        subject: "CN=b.example".to_string(),
        issuer: "CN=Example CA".to_string(),
        key_algorithm: "rsa".to_string(),
        key_bits: Some(2048),
        curve: None,
        dns_names: Vec::new(),
        signature_algorithm: "rsa-pkcs1-sha256".to_string(),
        not_before: "2026-01-02T00:00:00Z".to_string(),
        not_after: "2027-03-04T00:00:00Z".to_string(),
        sha256: "ab".repeat(32),
    }];
    result.validation = ChainValidation::Invalid(ValidationFailure::UntrustedIssuer);
    result.terminator = Terminator::Recognized {
        provider: "Vercel".to_string(),
        kind: TerminatorKind::Cdn,
        evidence: vec!["vercel-san".to_string()],
    };
    result
}

fn report() -> EndpointReport {
    let results = [
        measured("a.example", &["X25519MLKEM768", "X25519"]),
        with_chain(measured("b.example", &["X25519"])),
        measured("c.example", &["MLKEM768"]),
        result(
            "d.example",
            TargetStatus::Refused,
            "the connection was refused",
        ),
    ];
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    EndpointReport::build(&results, &table, &taxonomy)
}

fn assert_golden(name: &str, text: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/endpoint")
        .join(name);
    if std::env::var_os("TORVON_BLESS").is_some() {
        std::fs::write(&path, text).expect("write golden");
    }
    let expected = std::fs::read_to_string(path).expect("golden file");
    assert_eq!(text, expected.replace("\r\n", "\n"), "{name}");
}

#[test]
fn the_text_report_matches_its_golden_file() {
    let text = EndpointTextReporter.render(&report()).expect("render");
    assert!(text.starts_with("a.example:443: Hybrid ML-KEM (informational); client negotiates "));
    assert_golden("report.txt", &text);
}

#[test]
fn the_json_report_matches_its_golden_file() {
    let text = EndpointJsonReporter.render(&report()).expect("render");
    assert_golden("report.json", &text);
}

#[test]
fn the_html_report_matches_its_golden_file() {
    let text = EndpointHtmlReporter.render(&report()).expect("render");
    assert_golden("report.html", &text);
}

#[test]
fn a_certificate_name_cannot_add_markup_to_the_page() {
    let mut hostile = with_chain(measured("b.example", &["X25519"]));
    hostile.chain[0].subject = "CN=<script>x</script>\u{1b}".to_string();
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let report = EndpointReport::build(&[hostile], &table, &taxonomy);
    let page = EndpointHtmlReporter.render(&report).expect("render");
    assert!(!page.contains("<script"), "{page}");
    assert!(
        page.contains("CN=&lt;script&gt;x&lt;/script&gt;\\u{001b}"),
        "{page}"
    );
    for fetched in ["http://", "https://", "src=", "@import", "url("] {
        assert!(!page.contains(fetched), "{fetched}");
    }
}
