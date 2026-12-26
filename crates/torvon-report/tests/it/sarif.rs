//! `torvon.sarif`: its shape, its structural schema, its escaping, its limit and its determinism.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_fixture;

use report_fixture::{build, content, empty_rules, file_of, seed, FindingSeed, TOOL};
use serde_json::Value;
use torvon_cbom::{
    Context, IncompleteEntry, IncompleteReason, LibraryFinding, Location, PackageType, Relation,
    Severity,
};
use torvon_detect::ScanSummary;
use torvon_report::{
    Report, ReportInput, Reporter, SarifReporter, MAX_LISTED_FINDINGS, MAX_SARIF_RESULTS,
};
use torvon_rules::{
    ContextWords, Language, LoadedRuleSet, Pattern, Rule, Severity as RuleSeverity,
};

const SCHEMA: &str = include_str!("../../schemas/sarif-structure.schema.json");

fn render(report: &Report) -> String {
    SarifReporter::default().render(report).expect("renders")
}

fn run_with_inventory(report: &Report) -> Value {
    let reporter = SarifReporter {
        include_inventory: true,
    };
    parse(&reporter.render(report).expect("renders"))["runs"][0].clone()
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

fn run_of(report: &Report) -> Value {
    parse(&render(report))["runs"][0].clone()
}

#[test]
fn the_document_is_sarif_2_1_0_with_one_run_two_space_indent_and_one_trailing_newline() {
    let text = render(&sample());
    assert!(text.ends_with("}\n") && !text.ends_with("\n\n"));
    assert!(text.starts_with("{\n  \"$schema\": \"https://json.schemastore.org/sarif-2.1.0.json\""));
    let document = parse(&text);
    assert_eq!(document["version"], "2.1.0");
    assert_eq!(document["runs"].as_array().map(Vec::len), Some(1));
}

#[test]
fn the_driver_names_the_tool_and_its_version_and_lists_each_rule_that_fired_once() {
    let run = run_of(&sample());
    let driver = &run["tool"]["driver"];
    assert_eq!(driver["name"], "torvon");
    assert_eq!(driver["version"], "0.1.0");
    let ids: Vec<&str> = driver["rules"]
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|rule| rule["id"].as_str())
        .collect();
    assert_eq!(ids, ["GO-MD5", "JAVA-RSA"]);
}

#[test]
fn a_rule_carries_the_three_texts_github_requires_and_a_default_level() {
    let run = run_of(&sample());
    let rule = &run["tool"]["driver"]["rules"][1];
    assert_eq!(rule["id"], "JAVA-RSA");
    for text in [
        &rule["shortDescription"]["text"],
        &rule["fullDescription"]["text"],
        &rule["help"]["text"],
    ] {
        assert_eq!(text, "fix JAVA-RSA");
    }
    assert_eq!(rule["defaultConfiguration"]["level"], "error");
}

#[test]
fn a_rule_without_a_recommendation_uses_its_id_and_long_texts_are_cut_for_github() {
    let mut data = content(&[seed("R-EMPTY", Severity::Low, "go", "a.go", 1)]);
    data.findings[0].recommendation = String::new();
    let rule = run_of(&build(&data, &ScanSummary::default(), &empty_rules()))["tool"]["driver"]
        ["rules"][0]
        .clone();
    assert_eq!(rule["shortDescription"]["text"], "R-EMPTY");
    assert_eq!(rule["help"]["text"], "R-EMPTY");

    let mut data = content(&[seed("R-LONG", Severity::Low, "go", "a.go", 1)]);
    data.findings[0].recommendation = "x".repeat(3000);
    let rule = run_of(&build(&data, &ScanSummary::default(), &empty_rules()))["tool"]["driver"]
        ["rules"][0]
        .clone();
    assert_eq!(
        rule["shortDescription"]["text"].as_str().map(str::len),
        Some(1024)
    );
    assert_eq!(
        rule["fullDescription"]["text"].as_str().map(str::len),
        Some(1024)
    );
    assert_eq!(rule["help"]["text"].as_str().map(str::len), Some(3000));
}

#[test]
fn a_result_has_the_rule_level_message_location_and_properties_of_the_contract() {
    let run = run_of(&sample());
    let results = run["results"].as_array().expect("array");
    assert_eq!(results.len(), 3);
    let first = &results[0];
    assert_eq!(first["ruleId"], "JAVA-RSA");
    assert_eq!(first["level"], "error");
    assert_eq!(first["message"]["text"], "RSA: fix JAVA-RSA");
    let place = &first["locations"][0]["physicalLocation"];
    assert_eq!(place["artifactLocation"]["uri"], "src/A.java");
    assert_eq!(place["region"]["startLine"], 7);
    assert!(place["artifactLocation"].get("uriBaseId").is_none());
    let properties = first["properties"].as_object().expect("object");
    let mut keys: Vec<&str> = properties.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "asset",
            "context",
            "key_size",
            "pqc",
            "primitive",
            "severity"
        ]
    );
    assert_eq!(first["properties"]["severity"], "high");
    assert_eq!(first["properties"]["key_size"], 1024);
}

#[test]
fn severities_map_to_error_warning_and_note() {
    let items = [
        seed("R", Severity::Critical, "go", "a.go", 1),
        seed("R", Severity::High, "go", "b.go", 1),
        seed("R", Severity::Medium, "go", "c.go", 1),
        seed("R", Severity::Low, "go", "d.go", 1),
        seed("R", Severity::Informational, "go", "e.go", 1),
    ];
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let results = run_with_inventory(&report)["results"].clone();
    let levels: Vec<&str> = results
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|result| result["level"].as_str())
        .collect();
    assert_eq!(levels, ["error", "error", "warning", "note", "note"]);
    assert_eq!(results[4]["properties"]["severity"], "informational");
}

#[test]
fn an_unknown_line_points_to_line_one_and_an_unknown_key_size_is_left_out() {
    let mut data = content(&[seed("R", Severity::Low, "go", "a.go", 1)]);
    file_of(&mut data.findings[0]).line = None;
    data.assets[0].key_size = None;
    let document = parse(&render(&build(
        &data,
        &ScanSummary::default(),
        &empty_rules(),
    )));
    let result = &document["runs"][0]["results"][0];
    assert_eq!(
        result["locations"][0]["physicalLocation"]["region"]["startLine"],
        1
    );
    assert!(result["properties"].get("key_size").is_none());
    assert_eq!(schema_errors(&document), Vec::<String>::new());
}

#[test]
fn no_fingerprint_no_base_uri_no_working_directory_no_coverage_no_time() {
    let text = render(&sample());
    for name in [
        "partialFingerprints",
        "fingerprints",
        "originalUriBaseIds",
        "uriBaseId",
        "workingDirectory",
        "startTimeUtc",
        "endTimeUtc",
        "coverage",
        "snippet",
    ] {
        assert!(!text.contains(name), "{name}");
    }
}

#[test]
fn a_complete_scan_is_successful_and_not_source_files_do_not_make_it_partial() {
    let summary = ScanSummary {
        not_source: 40,
        ..ScanSummary::default()
    };
    let run = run_of(&build(&content(&[]), &summary, &empty_rules()));
    assert_eq!(run["invocations"][0]["executionSuccessful"], true);
    assert_eq!(run["properties"]["skipped_files"], 0);
    assert_eq!(run["properties"]["incomplete_files"], 0);
    assert_eq!(run["properties"]["findings_left_out"], 0);
}

#[test]
fn a_skipped_file_an_incomplete_file_or_a_left_out_finding_makes_the_run_partial() {
    let skipped = ScanSummary {
        declaration_files: 2,
        ..ScanSummary::default()
    };
    let run = run_of(&build(&content(&[]), &skipped, &empty_rules()));
    assert_eq!(run["invocations"][0]["executionSuccessful"], false);
    assert_eq!(run["properties"]["skipped_files"], 2);

    let incomplete = ScanSummary {
        incomplete: vec![IncompleteEntry {
            file: "big.java".to_string(),
            reason: IncompleteReason::TooLarge,
        }],
        incomplete_more: 4,
        ..ScanSummary::default()
    };
    let run = run_of(&build(&content(&[]), &incomplete, &empty_rules()));
    assert_eq!(run["invocations"][0]["executionSuccessful"], false);
    assert_eq!(run["properties"]["incomplete_files"], 5);

    let mut report = sample();
    report.above_informational_left_out = 3;
    let run = run_of(&report);
    assert_eq!(run["invocations"][0]["executionSuccessful"], false);
    assert_eq!(run["properties"]["findings_left_out"], 3);
}

#[test]
fn the_run_carries_the_not_measured_list_and_never_a_path() {
    let run = run_of(&sample());
    assert_eq!(
        run["properties"]["not_measured"],
        serde_json::json!(torvon_report::NOT_MEASURED)
    );
    let incomplete = ScanSummary {
        incomplete: vec![IncompleteEntry {
            file: "secret/dir/big.java".to_string(),
            reason: IncompleteReason::TooLarge,
        }],
        ..ScanSummary::default()
    };
    let text = render(&build(&content(&[]), &incomplete, &empty_rules()));
    assert!(!text.contains("secret/dir"));
}

#[test]
fn the_output_validates_against_the_structural_schema_and_an_unnamed_key_does_not() {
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
    extra["runs"][0]["results"][0]["snippet"] = Value::String("x".to_string());
    assert!(!schema_errors(&extra).is_empty());
    let mut top = parse(&render(&sample()));
    top["note"] = Value::Null;
    assert!(!schema_errors(&top).is_empty());
    let mut fingerprint = parse(&render(&sample()));
    fingerprint["runs"][0]["results"][0]["partialFingerprints"] = serde_json::json!({});
    assert!(!schema_errors(&fingerprint).is_empty());
}

#[test]
fn the_schema_rejects_what_github_would_reject() {
    for edit in [
        |d: &mut Value| d["version"] = Value::String("2.0.0".to_string()),
        |d: &mut Value| {
            d["runs"][0]["results"][0]["message"]["text"] = Value::String(String::new());
        },
        |d: &mut Value| {
            d["runs"][0]["tool"]["driver"]["rules"][0]["help"]["text"] =
                Value::String(String::new());
        },
        |d: &mut Value| {
            d["runs"][0]["results"][0]["locations"] = serde_json::json!([]);
        },
        |d: &mut Value| {
            d["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["region"]["startLine"] =
                serde_json::json!(0);
        },
    ] {
        let mut document = parse(&render(&sample()));
        edit(&mut document);
        assert!(!schema_errors(&document).is_empty());
    }
}

/// ESC and a right-to-left override, planted in every string that comes from the tree or a rule.
const HOSTILE: &str = "x\u{1b}[31m\u{202e}y\\z";

fn hostile_report() -> Report {
    let mut data = content(&[seed("R", Severity::High, "java", "a.java", 1)]);
    data.findings[0].rule_id = format!("R{HOSTILE}");
    file_of(&mut data.findings[0]).file = format!("d <&>/f{HOSTILE}.java");
    data.findings[0].recommendation = format!("fix{HOSTILE}");
    data.assets[0].algorithm = format!("RSA{HOSTILE}");
    let input = ReportInput {
        content: &data,
        summary: &ScanSummary::default(),
        rules: &empty_rules(),
        tool: &format!("tool{HOSTILE}"),
    };
    Report::build(&input).expect("report builds")
}

#[test]
fn no_raw_escape_or_override_character_reaches_the_document() {
    let text = render(&hostile_report());
    assert!(!text.contains('\u{1b}') && !text.contains('\u{202e}'));
    assert!(!text.contains("\\u001b"));
    assert_eq!(
        schema_errors(&parse(&text)),
        Vec::<String>::new(),
        "a hostile tool line must not break the schema"
    );
}

#[test]
fn texts_use_the_display_escape_and_the_uri_is_percent_encoded() {
    let run = run_of(&hostile_report());
    let shown = torvon_report::visible(HOSTILE);
    let result = &run["results"][0];
    assert_eq!(result["ruleId"], format!("R{shown}"));
    assert_eq!(result["message"]["text"], format!("RSA{shown}: fix{shown}"));
    let uri = result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
        .as_str()
        .expect("string");
    assert_eq!(uri, "d%20%3C%26%3E/fx%1B%5B31m%E2%80%AEy%5Cz.java");
    assert!(uri.is_ascii());
    assert_eq!(run["tool"]["driver"].get("version"), None);
}

#[test]
fn non_ascii_names_are_percent_encoded_by_byte() {
    let mut data = content(&[seed("R", Severity::Low, "go", "a.go", 1)]);
    file_of(&mut data.findings[0]).file = "açúcar/信.go".to_string();
    let run = run_of(&build(&data, &ScanSummary::default(), &empty_rules()));
    assert_eq!(
        run["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "a%C3%A7%C3%BAcar/%E4%BF%A1.go"
    );
}

#[test]
fn the_same_report_gives_the_same_bytes() {
    assert_eq!(render(&sample()), render(&sample()));
}

fn many(count: usize) -> Vec<FindingSeed> {
    (0..count)
        .map(|_| seed("R", Severity::Low, "go", "a.go", 1))
        .collect()
}

#[test]
fn a_run_is_cut_at_the_github_limit_and_says_how_many_were_left_out() {
    assert_eq!(MAX_SARIF_RESULTS, 25_000);
    let at_limit = build(
        &content(&many(MAX_SARIF_RESULTS)),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let run = run_of(&at_limit);
    assert_eq!(
        run["results"].as_array().map(Vec::len),
        Some(MAX_SARIF_RESULTS)
    );
    assert_eq!(run["invocations"][0]["executionSuccessful"], true);

    let over = build(
        &content(&many(MAX_SARIF_RESULTS + 7)),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let run = run_of(&over);
    assert_eq!(
        run["results"].as_array().map(Vec::len),
        Some(MAX_SARIF_RESULTS)
    );
    assert_eq!(run["properties"]["findings_left_out"], 7);
    assert_eq!(run["invocations"][0]["executionSuccessful"], false);
}

#[test]
fn findings_left_out_by_the_model_add_to_those_left_out_by_the_sarif_limit() {
    let mut report = build(
        &content(&many(MAX_SARIF_RESULTS + 2)),
        &ScanSummary::default(),
        &empty_rules(),
    );
    report.above_informational_left_out = 5;
    assert_eq!(run_of(&report)["properties"]["findings_left_out"], 7);
}

#[test]
fn a_rule_has_the_security_severity_of_its_severity_and_the_security_tag() {
    for (severity, score) in [
        (Severity::Critical, "9.5"),
        (Severity::High, "8.0"),
        (Severity::Medium, "5.5"),
        (Severity::Low, "2.0"),
    ] {
        let data = content(&[seed("R", severity, "go", "a.go", 1)]);
        let run = run_of(&build(&data, &ScanSummary::default(), &empty_rules()));
        let properties = &run["tool"]["driver"]["rules"][0]["properties"];
        assert_eq!(properties["security-severity"], score);
        assert_eq!(properties["tags"], serde_json::json!(["security"]));
    }
}

#[test]
fn a_rule_with_several_severities_shows_the_highest() {
    let rules = run_of(&sample())["tool"]["driver"]["rules"].clone();
    assert_eq!(rules[1]["id"], "JAVA-RSA");
    assert_eq!(rules[1]["properties"]["security-severity"], "8.0");
}

#[test]
fn only_a_quantum_vulnerable_rule_is_tagged_pqc_vulnerable() {
    let mut data = content(&[seed("R", Severity::High, "go", "a.go", 1)]);
    data.findings[0].pqc = torvon_cbom::Pqc::Vulnerable;
    data.findings[0].family = Some(torvon_cbom::Family::Rsa);
    let document = parse(&render(&build(
        &data,
        &ScanSummary::default(),
        &empty_rules(),
    )));
    assert_eq!(
        document["runs"][0]["tool"]["driver"]["rules"][0]["properties"]["tags"],
        serde_json::json!(["security", "pqc-vulnerable"])
    );
    assert_eq!(schema_errors(&document), Vec::<String>::new());
}

#[test]
fn the_driver_states_a_semantic_version_and_an_information_address() {
    let driver = run_of(&sample())["tool"]["driver"].clone();
    assert_eq!(driver["semanticVersion"], driver["version"]);
    assert_eq!(
        driver["informationUri"],
        "https://github.com/TorvonHQ/torvon"
    );
    let unversioned = run_of(&hostile_report())["tool"]["driver"].clone();
    assert_eq!(unversioned.get("semanticVersion"), None);
}

fn official_schema_errors(document: &Value) -> Vec<String> {
    let schema: Value =
        serde_json::from_str(include_str!("../../schemas/sarif-2.1.0.schema.json")).expect("JSON");
    let validator = jsonschema::validator_for(&schema).expect("schema compiles");
    validator
        .iter_errors(document)
        .map(|error| error.to_string())
        .collect()
}

#[test]
fn the_output_validates_against_the_official_sarif_schema() {
    for report in [sample(), hostile_report()] {
        let errors = official_schema_errors(&parse(&render(&report)));
        assert_eq!(errors, Vec::<String>::new());
    }
}

/// An informational finding and a declared library, the two kinds of inventory entry.
fn inventory_report() -> Report {
    let mut data = content(&[seed("I", Severity::Informational, "go", "i.go", 1)]);
    data.libraries = vec![LibraryFinding {
        rule_id: "lib-alpha".to_string(),
        package_type: PackageType::Npm,
        package: "alpha".to_string(),
        resolved_version: None,
        version_spec: Some("^1.0".to_string()),
        relation: Relation::Direct,
        location: Location::new("package.json", Some(4)),
        recommendation: "Review it.".to_string(),
        context: Context::Main,
    }];
    build(&data, &ScanSummary::default(), &empty_rules())
}

#[test]
fn the_output_with_inventory_validates_against_the_official_sarif_schema() {
    let reporter = SarifReporter {
        include_inventory: true,
    };
    let document = parse(&reporter.render(&inventory_report()).expect("renders"));
    let results = document["runs"][0]["results"].as_array().map(Vec::len);
    assert_eq!(results, Some(2));
    assert_eq!(official_schema_errors(&document), Vec::<String>::new());
}

fn titled_rules(id: &str, title: &str) -> LoadedRuleSet {
    let pattern = Pattern::Regex {
        expression: "x".to_string(),
        context: ContextWords::default(),
    };
    let text = format!("fix {id}");
    let mut rule = Rule::new(id, Language::Go, pattern, RuleSeverity::High, &text);
    rule.title = Some(title.to_string());
    LoadedRuleSet::new(vec![rule])
}

#[test]
fn the_title_of_a_rule_is_its_short_description_and_the_recommendation_stays() {
    let data = content(&[
        seed("R", Severity::High, "go", "a.go", 1),
        seed("S", Severity::Low, "go", "b.go", 1),
    ]);
    let rules = titled_rules("R", "Short name");
    let run = run_of(&build(&data, &ScanSummary::default(), &rules));
    let descriptors = &run["tool"]["driver"]["rules"];
    assert_eq!(descriptors[0]["shortDescription"]["text"], "Short name");
    assert_eq!(descriptors[0]["fullDescription"]["text"], "fix R");
    assert_eq!(descriptors[0]["help"]["text"], "fix R");
    assert_eq!(descriptors[1]["shortDescription"]["text"], "fix S");
}

fn informational(count: usize) -> Vec<FindingSeed> {
    (0..count)
        .map(|_| seed("I", Severity::Informational, "go", "i.go", 1))
        .collect()
}

#[test]
fn by_default_inventory_is_not_listed_and_does_not_make_the_run_partial() {
    let report = build(
        &content(&informational(3)),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let run = run_of(&report);
    assert_eq!(run["results"], serde_json::json!([]));
    assert_eq!(run["tool"]["driver"]["rules"], serde_json::json!([]));
    assert_eq!(run["invocations"][0]["executionSuccessful"], true);
    assert_eq!(run["properties"]["findings_left_out"], 0);
}

#[test]
fn with_inventory_an_informational_finding_is_a_note_without_a_security_severity() {
    let report = build(
        &content(&informational(1)),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let run = run_with_inventory(&report);
    assert_eq!(run["results"][0]["level"], "note");
    let properties = &run["tool"]["driver"]["rules"][0]["properties"];
    assert_eq!(properties["tags"], serde_json::json!(["security"]));
    assert_eq!(properties.get("security-severity"), None);
}

#[test]
fn the_result_limit_applies_after_the_inventory_is_left_out() {
    let mut items = informational(5);
    items.extend(many(MAX_SARIF_RESULTS));
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let run = run_of(&report);
    assert_eq!(run["properties"]["findings_left_out"], 0);
    assert_eq!(
        run["results"].as_array().map(Vec::len),
        Some(MAX_SARIF_RESULTS)
    );
    assert_eq!(
        run_with_inventory(&report)["properties"]["findings_left_out"],
        5
    );
}

#[test]
fn inventory_cut_by_the_model_limit_is_not_a_left_out_alert() {
    let mut items = informational(MAX_LISTED_FINDINGS);
    items.extend(many(1));
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let run = run_of(&report);
    assert_eq!(run["properties"]["findings_left_out"], 0);
    assert_eq!(run["invocations"][0]["executionSuccessful"], true);
    // One beyond the model limit, and what the result limit cuts of those it kept.
    assert_eq!(
        run_with_inventory(&report)["properties"]["findings_left_out"],
        MAX_LISTED_FINDINGS - MAX_SARIF_RESULTS + 1
    );
}

#[test]
fn the_tool_line_of_the_fixture_has_a_version_the_reporter_can_read() {
    assert!(TOOL.starts_with("torvon 0.1.0 "));
}

#[test]
fn the_rule_descriptor_takes_the_rule_recommendation_without_a_note() {
    let mut data = report_fixture::one_rule_with_a_note();
    data.findings[0].recommendation = "fix (first note)".to_string();
    let report = build(&data, &ScanSummary::default(), &titled_rules("R", "Title"));
    let run = run_of(&report);
    let descriptor = &run["tool"]["driver"]["rules"][0];
    assert_eq!(descriptor["help"]["text"], "fix R");
    assert_eq!(descriptor["fullDescription"]["text"], "fix R");
    let messages: Vec<String> = run["results"]
        .as_array()
        .expect("results")
        .iter()
        .map(|result| result["message"]["text"].to_string())
        .collect();
    assert!(messages[0].contains("(first note)"), "{messages:?}");
    assert!(messages[1].contains("(kind argument)"), "{messages:?}");
}
