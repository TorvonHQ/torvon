//! `torvon.findings.json`: its shape, its schema, its escaping and its determinism.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_fixture;

use report_fixture::{build, content, empty_rules, file_of, seed, TOOL};
use serde_json::Value;
use torvon_cbom::{IncompleteEntry, IncompleteReason, Severity};
use torvon_detect::ScanSummary;
use torvon_report::{visible, FindingsJsonReporter, Report, Reporter};

const SCHEMA: &str = include_str!("../../schemas/findings-v1.schema.json");

fn render(report: &Report) -> String {
    FindingsJsonReporter.render(report).expect("renders")
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("valid JSON")
}

fn schema_errors(document: &Value) -> Vec<String> {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("schema compiles");
    validator
        .iter_errors(document)
        .map(|error| error.to_string())
        .collect()
}

fn sample() -> Report {
    let items = [
        seed("JAVA-RSA", Severity::High, "java", "src/A.java", 7),
        seed("JAVA-RSA", Severity::Medium, "java", "src/B.java", 3),
        seed("GO-MD5", Severity::Low, "go", "main.go", 12),
    ];
    let summary = ScanSummary {
        files_analyzed: 3,
        ..ScanSummary::default()
    };
    build(&content(&items), &summary, &empty_rules())
}

#[test]
fn the_document_is_json_with_sorted_keys_two_space_indent_and_one_trailing_newline() {
    let text = render(&sample());
    assert!(text.ends_with("}\n") && !text.ends_with("\n\n"));
    assert!(text.starts_with("{\n  \"coverage\": {"), "{}", &text[..40]);
    let tops: Vec<usize> = [
        "coverage", "findings", "groups", "schema", "summary", "tool",
    ]
    .iter()
    .map(|key| text.find(&format!("\n  \"{key}\":")).expect("key present"))
    .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    parse(&text);
}

#[test]
fn the_top_level_carries_the_schema_number_and_the_tool_line() {
    let document = parse(&render(&sample()));
    assert_eq!(document["schema"], 1);
    assert_eq!(document["tool"], TOOL);
    assert_eq!(document["findings"].as_array().map(Vec::len), Some(3));
    assert_eq!(document["groups"].as_array().map(Vec::len), Some(2));
}

#[test]
fn a_finding_has_the_fields_of_the_contract_and_no_source_text() {
    let document = parse(&render(&sample()));
    let finding = document["findings"][0].as_object().expect("object");
    let mut keys: Vec<&str> = finding.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "algorithm",
            "asset",
            "context",
            "file",
            "key_size",
            "language",
            "line",
            "pqc",
            "primitive",
            "recommendation",
            "rule",
            "severity"
        ]
    );
    assert_eq!(finding["severity"], "high");
    assert_eq!(finding["asset"], "algorithm");
    assert_eq!(finding["key_size"], 1024);
    assert_eq!(finding["line"], 7);
}

#[test]
fn the_summary_lists_every_severity_even_at_zero() {
    let document = parse(&render(&sample()));
    let summary = &document["summary"];
    assert_eq!(summary["findings"], 3);
    assert_eq!(summary["by_severity"]["high"], 1);
    assert_eq!(summary["by_severity"]["critical"], 0);
    assert_eq!(summary["by_severity"]["informational"], 0);
    assert_eq!(summary["by_language"]["java"]["medium"], 1);
    assert!(summary["by_language"].get("python").is_none());
    assert_eq!(summary["by_context"]["main"], 3);
    assert_eq!(summary["by_context"]["test"], 0);
}

#[test]
fn groups_carry_the_rule_text_once_and_every_location() {
    let document = parse(&render(&sample()));
    let group = &document["groups"][0];
    assert_eq!(group["rule"], "JAVA-RSA");
    assert_eq!(group["severity"], "high");
    assert_eq!(group["count"], 2);
    assert_eq!(group["recommendation"], "fix JAVA-RSA");
    assert_eq!(group["locations"][1]["file"], "src/B.java");
}

#[test]
fn coverage_lists_nine_counters_and_the_fixed_not_measured_list() {
    let document = parse(&render(&sample()));
    let coverage = &document["coverage"];
    assert_eq!(coverage["files_analyzed"], 3);
    // The sample has no rules, so no language was searched.
    assert_eq!(coverage["languages"], serde_json::json!([]));
    assert_eq!(
        coverage["skipped"].as_object().map(serde_json::Map::len),
        Some(9)
    );
    assert_eq!(coverage["findings_left_out"], 0);
    assert_eq!(coverage["not_measured"].as_array().map(Vec::len), Some(23));
}

#[test]
fn the_documents_validate_against_the_schema_and_an_unnamed_key_does_not() {
    assert_eq!(
        schema_errors(&parse(&render(&sample()))),
        Vec::<String>::new()
    );
    let clean = build(
        &torvon_cbom::CbomContent::default(),
        &ScanSummary::default(),
        &empty_rules(),
    );
    assert_eq!(schema_errors(&parse(&render(&clean))), Vec::<String>::new());
    let mut extra = parse(&render(&sample()));
    extra["findings"][0]["source"] = Value::String("x".to_string());
    assert!(!schema_errors(&extra).is_empty());
    let mut top = parse(&render(&sample()));
    top["note"] = Value::Null;
    assert!(!schema_errors(&top).is_empty());
}

#[test]
fn the_same_report_gives_the_same_bytes() {
    assert_eq!(render(&sample()), render(&sample()));
}

#[test]
fn a_finding_without_a_line_or_key_size_is_null_and_still_valid() {
    let mut data = content(&[seed("R", Severity::Low, "go", "a.go", 1)]);
    file_of(&mut data.findings[0]).line = None;
    data.assets[0].key_size = None;
    let report = build(&data, &ScanSummary::default(), &empty_rules());
    let document = parse(&render(&report));
    assert_eq!(document["findings"][0]["line"], Value::Null);
    assert_eq!(document["findings"][0]["key_size"], Value::Null);
    assert_eq!(schema_errors(&document), Vec::<String>::new());
}

#[test]
fn findings_left_out_by_the_limit_are_counted_in_summary_and_coverage() {
    let mut report = sample();
    report.summary.total += 5;
    report.coverage.findings_left_out = 5;
    let document = parse(&render(&report));
    assert_eq!(document["summary"]["findings"], 8);
    assert_eq!(document["coverage"]["findings_left_out"], 5);
    assert_eq!(document["findings"].as_array().map(Vec::len), Some(3));
}

#[test]
fn incomplete_entries_are_listed_with_their_reason() {
    let summary = ScanSummary {
        incomplete: vec![IncompleteEntry {
            file: "big.java".to_string(),
            reason: IncompleteReason::TooLarge,
        }],
        incomplete_more: 4,
        ..ScanSummary::default()
    };
    let report = build(
        &torvon_cbom::CbomContent::default(),
        &summary,
        &empty_rules(),
    );
    let document = parse(&render(&report));
    assert_eq!(document["coverage"]["incomplete"][0]["file"], "big.java");
    assert_eq!(document["coverage"]["incomplete"][0]["reason"], "too-large");
    assert_eq!(document["coverage"]["incomplete_more"], 4);
}

/// ESC and a right-to-left override, planted in every string that comes from the tree or a rule.
const HOSTILE: &str = "x\u{1b}[31m\u{202e}y\\z";

fn hostile_report() -> Report {
    let mut data = content(&[seed("R", Severity::High, "java", "a.java", 1)]);
    data.findings[0].rule_id = format!("R{HOSTILE}");
    data.findings[0].language = format!("java{HOSTILE}");
    file_of(&mut data.findings[0]).file = format!("f{HOSTILE}.java");
    data.findings[0].recommendation = format!("fix{HOSTILE}");
    data.assets[0].algorithm = format!("RSA{HOSTILE}");
    let summary = ScanSummary {
        incomplete: vec![IncompleteEntry {
            file: format!("i{HOSTILE}.java"),
            reason: IncompleteReason::TooLarge,
        }],
        ..ScanSummary::default()
    };
    let input = torvon_report::ReportInput {
        content: &data,
        summary: &summary,
        rules: &empty_rules(),
        tool: &format!("tool{HOSTILE}"),
    };
    Report::build(&input).expect("report builds")
}

#[test]
fn no_raw_escape_or_override_character_reaches_the_document() {
    let text = render(&hostile_report());
    assert!(!text.contains('\u{1b}') && !text.contains('\u{202e}'));
    assert!(
        !text.contains("\\u001b"),
        "ESC must be shown, not JSON-escaped"
    );
}

#[test]
fn every_string_from_the_tree_or_a_rule_is_shown_in_the_escaped_form() {
    let document = parse(&render(&hostile_report()));
    let shown = visible(HOSTILE);
    let finding = &document["findings"][0];
    for (value, prefix) in [
        (&finding["rule"], "R"),
        (&finding["language"], "java"),
        (&finding["algorithm"], "RSA"),
        (&finding["recommendation"], "fix"),
        (&document["groups"][0]["rule"], "R"),
        (&document["groups"][0]["language"], "java"),
        (&document["groups"][0]["recommendation"], "fix"),
    ] {
        assert_eq!(value, &format!("{prefix}{shown}"));
    }
    assert_eq!(finding["file"], format!("f{shown}.java"));
    assert_eq!(
        document["groups"][0]["locations"][0]["file"],
        format!("f{shown}.java")
    );
    assert_eq!(
        document["coverage"]["incomplete"][0]["file"],
        format!("i{shown}.java")
    );
    assert_eq!(document["tool"], format!("tool{shown}"));
    assert!(document["summary"]["by_language"]
        .get(format!("java{shown}"))
        .is_some());
}

#[test]
fn markup_is_not_altered_in_json() {
    let mut data = content(&[seed("R", Severity::High, "java", "a.java", 1)]);
    file_of(&mut data.findings[0]).file = "<script>&\"'.java".to_string();
    let report = build(&data, &ScanSummary::default(), &empty_rules());
    let document = parse(&render(&report));
    assert_eq!(document["findings"][0]["file"], "<script>&\"'.java");
}

#[test]
fn json_objects_keep_their_keys_sorted_whatever_features_other_crates_enable() {
    let mut map = serde_json::Map::new();
    map.insert("b".to_string(), Value::Null);
    map.insert("a".to_string(), Value::Null);
    let keys: Vec<&String> = map.keys().collect();
    assert_eq!(keys, ["a", "b"], "serde_json lost sorted objects");
}

#[test]
fn every_incomplete_reason_is_named_by_the_schema() {
    for reason in IncompleteReason::ALL {
        let summary = ScanSummary {
            incomplete: vec![IncompleteEntry {
                file: "a.java".to_string(),
                reason: *reason,
            }],
            ..ScanSummary::default()
        };
        let report = build(
            &torvon_cbom::CbomContent::default(),
            &summary,
            &empty_rules(),
        );
        let errors = schema_errors(&parse(&render(&report)));
        assert!(errors.is_empty(), "{reason:?}: {errors:?}");
    }
}

#[test]
fn a_mode_is_written_only_when_the_asset_has_one() {
    let items = [seed("JAVA-AES", Severity::Low, "java", "src/A.java", 7)];
    let mut content = content(&items);
    content.assets[0].mode = Some(torvon_cbom::Mode::Gcm);
    let report = build(&content, &ScanSummary::default(), &empty_rules());
    let document = parse(&render(&report));
    assert_eq!(document["findings"][0]["mode"], "gcm");
    assert!(schema_errors(&document).is_empty());
    assert!(parse(&render(&sample()))["findings"][0]
        .get("mode")
        .is_none());
}

#[test]
fn a_written_name_is_carried_only_when_the_finding_has_one() {
    let items = [seed("JAVA-SHA", Severity::Low, "java", "src/A.java", 7)];
    let mut content = content(&items);
    content.findings[0].name_as_written = Some("sha1".to_string());
    let report = build(&content, &ScanSummary::default(), &empty_rules());
    let document = parse(&render(&report));
    assert_eq!(document["findings"][0]["name_as_written"], "sha1");
    assert!(schema_errors(&document).is_empty());
    assert!(parse(&render(&sample()))["findings"][0]
        .get("name_as_written")
        .is_none());
}

#[test]
fn findings_of_one_rule_with_different_notes_keep_their_own_text() {
    let data = report_fixture::one_rule_with_a_note();
    let report = report_fixture::build(
        &data,
        &ScanSummary::default(),
        &report_fixture::empty_rules(),
    );
    let document = parse(&render(&report));
    let groups = document["groups"].as_array().expect("groups");
    let texts: Vec<_> = groups
        .iter()
        .map(|group| (&group["recommendation"], &group["locations"][0]["file"]))
        .collect();
    assert_eq!(groups.len(), 2);
    assert_eq!(texts[0], (&"fix R".into(), &"a.go".into()));
    assert_eq!(texts[1], (&"fix R (kind argument)".into(), &"b.go".into()));
}
