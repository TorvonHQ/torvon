//! PQC in the report model and in every format.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use serde_json::Value;
use torvon_cbom::{CbomContent, Family, Pqc, Severity, Status, Track};
use torvon_detect::ScanSummary;
use torvon_report::{FindingsJsonReporter, HtmlReporter, Report, Reporter, SarifReporter};
use torvon_rules::{builtin_rules, Language};

use crate::report_fixture;
use report_fixture::{build, content, empty_rules, seed};

/// Five findings, one per file `a.java` to `e.java`, all high.
fn marked() -> CbomContent {
    let mut content = content(&[
        seed("PLAIN", Severity::High, "java", "a.java", 1),
        seed("KEX", Severity::High, "java", "b.java", 1),
        seed("SIGN", Severity::High, "java", "c.java", 1),
        seed("KEY", Severity::High, "java", "d.java", 1),
        seed("NEW", Severity::High, "java", "e.java", 1),
    ]);
    let values = [
        (Pqc::NotFlagged, None, None, None),
        (
            Pqc::Vulnerable,
            Some(Family::EllipticCurve),
            Some(Track::A),
            Some(Status::CollectableToday),
        ),
        (Pqc::Vulnerable, Some(Family::Rsa), Some(Track::B), None),
        (Pqc::Vulnerable, Some(Family::Unknown), None, None),
        (Pqc::PostQuantum, None, None, None),
    ];
    for (finding, (pqc, family, track, status)) in content.findings.iter_mut().zip(values) {
        finding.pqc = pqc;
        finding.family = family;
        finding.track = track;
        finding.status = status;
    }
    content
}

fn report() -> Report {
    build(&marked(), &ScanSummary::default(), &empty_rules())
}

#[test]
fn the_counts_split_by_use_and_by_family_and_add_up() {
    let pqc = report().pqc;
    assert_eq!(
        (pqc.key_exchange, pqc.signature, pqc.undetermined),
        (1, 1, 1)
    );
    assert_eq!(pqc.vulnerable(), 3);
    assert_eq!((pqc.post_quantum, pqc.hybrid, pqc.not_flagged), (1, 0, 1));
    let by_family: u32 = Family::ALL.iter().map(|f| pqc.of_family(*f)).sum();
    assert_eq!(by_family, 3);
    assert_eq!(pqc.of_family(Family::Rsa), 1);
}

#[test]
fn vulnerable_findings_come_first_within_a_severity() {
    let files: Vec<_> = report().findings.iter().map(|f| f.file.clone()).collect();
    assert_eq!(files, ["b.java", "c.java", "d.java", "a.java", "e.java"]);
}

#[test]
fn a_language_without_post_quantum_rules_is_named_when_analyzed() {
    let rules = builtin_rules().expect("catalogue");
    let mut summary = ScanSummary::default();
    let none = build(&CbomContent::default(), &summary, &rules).pqc;
    assert!(none.no_post_quantum_detection.is_empty());
    for language in [Language::Java, Language::Ts, Language::Csharp] {
        summary.by_language.record(language, false);
    }
    let all = build(&CbomContent::default(), &summary, &rules).pqc;
    assert_eq!(all.no_post_quantum_detection, ["csharp"]);
}

#[test]
fn findings_json_has_the_fields_and_the_counts() {
    let text = FindingsJsonReporter.render(&report()).expect("renders");
    let document: Value = serde_json::from_str(&text).expect("json");
    let first = &document["findings"][0];
    assert_eq!(first["pqc"], "vulnerable");
    assert_eq!(first["family"], "elliptic-curve");
    assert_eq!(first["track"], "A");
    assert_eq!(first["status"], "collectable-today");
    assert!(document["findings"][3].get("family").is_none());
    let pqc = &document["summary"]["pqc"];
    assert_eq!(pqc["vulnerable"]["key_exchange"], 1);
    assert_eq!(pqc["vulnerable"]["undetermined"], 1);
    assert_eq!(pqc["vulnerable_by_family"]["elliptic_curve"], 1);
    assert_eq!(pqc["vulnerable_by_family"]["dsa"], 0);
    assert_eq!(pqc["post_quantum"], 1);
    assert_eq!(pqc["libraries_not_classified"], 0);
    assert!(document["coverage"]["no_post_quantum_detection"].is_array());
}

#[test]
fn html_opens_with_the_pqc_summary_and_marks_vulnerable_findings() {
    let page = HtmlReporter.render(&report()).expect("renders");
    let pqc = page.find("id=\"section-0\"").expect("pqc section");
    assert!(pqc < page.find("id=\"section-1\"").expect("summary"));
    for text in [
        "quantum-vulnerable",
        "elliptic-curve",
        "family not determined",
        "use not determined",
        "shows that nothing is vulnerable",
    ] {
        assert!(page.contains(text), "{text}");
    }
    // The page policy says `unsafe-inline`, so only the body is read.
    let body = page.split("<body>").nth(1).expect("body");
    assert!(!body.to_lowercase().contains("safe"));
}

#[test]
fn a_result_with_nothing_found_still_shows_the_pqc_section_and_its_limit() {
    let empty = build(
        &CbomContent::default(),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let page = HtmlReporter.render(&empty).expect("renders");
    assert!(page.contains("id=\"section-0\""));
    assert!(page.contains("shows that nothing is vulnerable"));
}

#[test]
fn sarif_tags_the_results() {
    let inventory = SarifReporter {
        include_inventory: true,
    };
    let text = inventory.render(&report()).expect("renders");
    let document: Value = serde_json::from_str(&text).expect("json");
    let results = document["runs"][0]["results"].as_array().expect("results");
    assert_eq!(results[0]["properties"]["tags"][0], "pqc-vulnerable");
    assert_eq!(results[0]["properties"]["family"], "elliptic-curve");
    assert_eq!(results[3]["properties"]["pqc"], "not-flagged");
    assert!(results[3]["properties"].get("tags").is_none());
    assert_eq!(results[4]["properties"]["tags"][0], "post-quantum");
}
