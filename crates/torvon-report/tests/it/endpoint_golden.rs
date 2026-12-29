//! The endpoint text, JSON and HTML reports against their golden files. `TORVON_BLESS=1` rewrites them;
//! review the diff by hand.

use std::path::Path;

use torvon_endpoint::{builtin_taxonomy, Acceptance, TargetStatus};
use torvon_report::{
    EndpointHtmlReporter, EndpointJsonReporter, EndpointReport, EndpointReporter,
    EndpointTextReporter,
};

use crate::endpoint_fixture::{measured, report_of, result, rich_results, with_chain, LONG_HOST};

const PLAIN: EndpointTextReporter = EndpointTextReporter {
    color: false,
    summary_only: false,
};

/// The results of the JSON golden. They stay as they were: the JSON shape does not change.
fn json_report() -> EndpointReport {
    report_of(&[
        measured("a.example", &["X25519MLKEM768", "X25519"]),
        with_chain(measured("b.example", &["X25519"])),
        measured("c.example", &["MLKEM768"]),
        result(
            "d.example",
            TargetStatus::Refused,
            "the connection was refused",
        ),
    ])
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
    let report = report_of(&rich_results());
    let text = PLAIN.render(&report).expect("render");
    assert_golden("report.txt", &text);
}

#[test]
fn the_summary_text_report_matches_its_golden_file() {
    let reporter = EndpointTextReporter {
        color: false,
        summary_only: true,
    };
    let text = reporter
        .render(&report_of(&rich_results()))
        .expect("render");
    assert_golden("report-summary.txt", &text);
}

#[test]
fn the_json_report_matches_its_golden_file() {
    let text = EndpointJsonReporter.render(&json_report()).expect("render");
    assert_golden("report.json", &text);
}

#[test]
fn the_html_report_matches_its_golden_file() {
    let report = report_of(&rich_results());
    let text = EndpointHtmlReporter.render(&report).expect("render");
    assert_golden("report.html", &text);
}

#[test]
fn a_certificate_name_cannot_add_markup_to_the_page() {
    let mut hostile = with_chain(measured("b.example", &["X25519"]));
    hostile.chain[0].subject = "CN=<script>x</script>\u{1b}".to_string();
    hostile.chain[0].issuer_name = "<img src=x>".to_string();
    hostile.terminator = torvon_endpoint::Terminator::Recognized {
        provider: "<b>Vercel</b>".to_string(),
        kind: torvon_endpoint::TerminatorKind::Cdn,
        evidence: vec!["<link href=x>".to_string()],
    };
    let host = measured("x.example", &["X25519"]);
    let page = EndpointHtmlReporter
        .render(&report_of(&[hostile, host]))
        .expect("render");
    assert!(
        page.contains("CN=&lt;script&gt;x&lt;/script&gt;\\u{001b}"),
        "{page}"
    );
    for forbidden in [
        "<script", "<img", "<b>", "<link", "@import", "url(", " src=",
    ] {
        assert!(!page.contains(forbidden), "{forbidden}");
    }
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let allowed: Vec<&str> = taxonomy
        .classes()
        .iter()
        .flat_map(|class| class.references.iter().map(|r| r.url.as_str()))
        .collect();
    assert!(!page.contains("http://"));
    for (at, _) in page.match_indices("https://") {
        let address = page[at..].split('"').next().unwrap_or_default();
        assert!(allowed.contains(&address), "{address}");
    }
}

fn json_rule_ids(report: &EndpointReport) -> Vec<String> {
    let text = EndpointJsonReporter.render(report).expect("render");
    let document: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    document["targets"][0]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|found| found["ruleId"].as_str().map(str::to_string))
        .collect()
}

#[test]
fn every_format_lists_the_same_findings() {
    let mut result = with_chain(measured("b.example", &["X25519"]));
    result.rsa_key_transport = Acceptance::Accepted;
    result.versions.push(("TLS 1.0", Acceptance::Accepted));
    let report = report_of(&[result]);
    let ids = [
        "kx-rsa-key-transport",
        "kx-classical-only",
        "kx-legacy-protocol",
        "cert-classical-key",
        "cert-untrusted-issuer",
    ];
    assert_eq!(json_rule_ids(&report), ids);
    let text = PLAIN.render(&report).expect("render");
    let page = EndpointHtmlReporter.render(&report).expect("render");
    for id in ids {
        assert!(text.contains(id), "{id}");
        assert!(page.contains(id), "{id}");
    }
}

#[test]
fn a_more_severe_certificate_finding_comes_before_the_key_exchange_one() {
    let report = report_of(&[with_chain(measured(LONG_HOST, &["X25519MLKEM768"]))]);
    assert_eq!(
        json_rule_ids(&report),
        [
            "cert-classical-key",
            "cert-untrusted-issuer",
            "kx-hybrid-mlkem"
        ]
    );
    let page = EndpointHtmlReporter.render(&report).expect("render");
    let at = |text: &str| page.find(text).expect("listed");
    assert!(at("cert-classical-key") < at("kx-hybrid-mlkem"));
}
