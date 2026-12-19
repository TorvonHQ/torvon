//! Declared libraries in the three formats: listed apart from findings, counted as
//! informational, and never described as used or vulnerable.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_fixture;

use report_fixture::{build, content, empty_rules, seed};
use serde_json::Value;
use torvon_cbom::{
    CbomContent, Context, LibraryFinding, Location, PackageType, Relation, Severity,
};
use torvon_detect::ScanSummary;
use torvon_report::{
    FindingsJsonReporter, HtmlReporter, Report, Reporter, SarifReporter, MAX_LISTED_FINDINGS,
};

fn library(package: &str, file: &str, relation: Relation) -> LibraryFinding {
    LibraryFinding {
        rule_id: format!("lib-{package}"),
        package_type: PackageType::Npm,
        package: package.to_string(),
        resolved_version: None,
        version_spec: Some("^1.0".to_string()),
        relation,
        location: Location::new(file, Some(4)),
        recommendation: "Review <this>.".to_string(),
        context: Context::Main,
    }
}

fn mixed() -> CbomContent {
    let mut all = content(&[seed("R", Severity::High, "java", "A.java", 1)]);
    all.libraries = vec![
        library("zeta", "b/package.json", Relation::Direct),
        library("alpha", "a/yarn.lock", Relation::Transitive),
    ];
    all
}

fn report(content: &CbomContent) -> Report {
    build(content, &ScanSummary::default(), &empty_rules())
}

fn rendered(reporter: &dyn Reporter, content: &CbomContent) -> String {
    reporter.render(&report(content)).expect("renders")
}

fn json(reporter: &dyn Reporter, content: &CbomContent) -> Value {
    serde_json::from_str(&rendered(reporter, content)).expect("JSON")
}

#[test]
fn libraries_count_as_informational_findings_and_are_sorted_by_place() {
    let report = report(&mixed());
    assert_eq!(report.summary.total, 3);
    assert_eq!(report.summary.by_severity.of(Severity::Informational), 2);
    assert_eq!(report.summary.main, 3);
    assert_eq!(report.findings.len(), 1);
    let names: Vec<&str> = report
        .libraries
        .iter()
        .map(|l| l.package.as_str())
        .collect();
    assert_eq!(names, ["alpha", "zeta"]);
    let languages: Vec<&str> = report
        .summary
        .by_language
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(languages, ["java", "manifest"]);
}

#[test]
fn the_findings_json_lists_libraries_apart() {
    let document = json(&FindingsJsonReporter, &mixed());
    assert_eq!(document["schema"], 1);
    assert_eq!(document["summary"]["findings"], 3);
    assert_eq!(document["findings"].as_array().expect("array").len(), 1);
    let first = &document["libraries"][0];
    assert_eq!(first["package"], "alpha");
    assert_eq!(first["package_type"], "npm");
    assert_eq!(first["relation"], "transitive");
    assert_eq!(first["version"], Value::Null);
    assert_eq!(first["version_spec"], "^1.0");
    assert_eq!(first["severity"], "informational");
    assert_eq!(first["line"], 4);
    let schema: Value = serde_json::from_str(include_str!("../../schemas/findings-v1.schema.json"))
        .expect("schema");
    let required = schema["$defs"]["library"]["required"]
        .as_array()
        .expect("list");
    assert_eq!(required.len(), first.as_object().expect("object").len());
}

#[test]
fn the_html_page_has_a_libraries_section_with_escaped_text() {
    let page = rendered(&HtmlReporter, &mixed());
    assert!(page.contains("Declared libraries"));
    assert!(page.contains("a/yarn.lock:4"));
    assert!(page.contains("Review &lt;this&gt;."));
    assert!(!page.contains("<this>"));
}

#[test]
fn a_report_with_only_libraries_shows_them_and_no_findings_table() {
    let only = CbomContent {
        libraries: vec![library("alpha", "package.json", Relation::Direct)],
        ..CbomContent::default()
    };
    let page = rendered(&HtmlReporter, &only);
    assert!(page.contains("Declared libraries"));
    assert!(!page.contains("aria-label=\"Findings\""));
    assert!(!page.contains("No finding was raised"));
}

const INVENTORY: SarifReporter = SarifReporter {
    include_inventory: true,
};

#[test]
fn sarif_reports_each_library_as_a_note_with_its_rule_when_asked() {
    let default = json(&SarifReporter::default(), &mixed());
    assert_eq!(
        default["runs"][0]["results"].as_array().map(Vec::len),
        Some(1)
    );
    let document = json(&INVENTORY, &mixed());
    let run = &document["runs"][0];
    let results = run["results"].as_array().expect("results");
    assert_eq!(results.len(), 3);
    assert_eq!(results[1]["level"], "note");
    assert_eq!(results[1]["properties"]["kind"], "library");
    assert!(results[1]["message"]["text"]
        .as_str()
        .is_some_and(|text| text.starts_with("Library listed: alpha")));
    assert!(results[2]["message"]["text"]
        .as_str()
        .is_some_and(|text| text.starts_with("Library declared: zeta ^1.0")));
    let rules = run["tool"]["driver"]["rules"].as_array().expect("rules");
    assert_eq!(rules.len(), 3);
}

#[test]
fn no_format_says_a_library_is_used_or_vulnerable() {
    let mut only = CbomContent {
        libraries: mixed().libraries,
        ..CbomContent::default()
    };
    only.libraries[0].recommendation = String::new();
    only.libraries[1].recommendation = String::new();
    let page = rendered(&HtmlReporter, &only);
    let section = &page[page
        .find("aria-label=\"Declared libraries\"")
        .expect("section")..];
    let section = &section[..section.find("</section>").expect("end")];
    let sarif = json(&INVENTORY, &only)["runs"][0]["results"].to_string();
    for text in [section.to_lowercase(), sarif.to_lowercase()] {
        assert!(!text.contains("used"), "{text}");
        assert!(!text.contains("vulnerab"), "{text}");
    }
}

#[test]
fn a_report_without_libraries_has_an_empty_list_and_no_section() {
    let plain = content(&[seed("R", Severity::High, "java", "A.java", 1)]);
    assert_eq!(
        json(&FindingsJsonReporter, &plain)["libraries"],
        Value::Array(Vec::new())
    );
    assert!(!rendered(&HtmlReporter, &plain).contains("Declared libraries"));
}

#[test]
fn one_listing_limit_covers_both_lists_and_the_notice_adds_up() {
    let many = LibraryFinding {
        relation: Relation::Direct,
        ..library("alpha", "package.json", Relation::Direct)
    };
    let mut all = content(&[seed("R", Severity::High, "java", "A.java", 1)]);
    all.libraries = (1..=MAX_LISTED_FINDINGS)
        .map(|line| LibraryFinding {
            location: Location::new("package.json", u32::try_from(line).ok()),
            ..many.clone()
        })
        .collect();
    let report = report(&all);
    assert_eq!(report.libraries.len(), MAX_LISTED_FINDINGS - 1);
    assert_eq!(report.coverage.findings_left_out, 1);
    let page = HtmlReporter.render(&report).expect("renders");
    assert!(page.contains("Showing 100,000 of 100,001 findings."));
}
