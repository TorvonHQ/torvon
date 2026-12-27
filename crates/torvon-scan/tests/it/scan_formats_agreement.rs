//! The four outputs of one run list the same findings, and the counts by
//! severity and by language add up the same way in each.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_support;

use std::collections::BTreeMap;

use report_support::{scan_to_dir, tree, written, ALL_FORMATS};
use serde_json::Value;
use tempfile::TempDir;

/// Rule, severity, language, file and line of one finding.
type Row = (String, String, String, String, String);

fn json(out: &TempDir, name: &str) -> Value {
    serde_json::from_str(&written(out, name)).expect("JSON")
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn findings_json_rows(document: &Value) -> Vec<Row> {
    let mut rows: Vec<Row> = document["findings"]
        .as_array()
        .expect("array")
        .iter()
        .map(|finding| {
            (
                text(&finding["rule"]),
                text(&finding["severity"]),
                text(&finding["language"]),
                text(&finding["file"]),
                finding["line"].to_string(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn cbom_rows(document: &Value) -> Vec<Row> {
    let mut by_number: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for component in document["components"].as_array().expect("array") {
        for property in component["properties"].as_array().into_iter().flatten() {
            let name = text(&property["name"]);
            let parts: Vec<&str> = name.split(':').collect();
            if let ["torvon", "finding", number, field] = parts.as_slice() {
                by_number
                    .entry((*number).to_string())
                    .or_default()
                    .insert((*field).to_string(), text(&property["value"]));
            }
        }
    }
    let mut rows: Vec<Row> = by_number
        .values()
        .map(|fields| {
            let field = |name: &str| fields.get(name).cloned().unwrap_or_default();
            (
                field("rule-id"),
                field("severity"),
                field("language"),
                field("file"),
                field("line"),
            )
        })
        .collect();
    rows.sort();
    rows
}

/// SARIF carries no language, so it is taken from the findings JSON by rule id.
fn sarif_rows(document: &Value, languages: &BTreeMap<String, String>) -> Vec<Row> {
    let mut rows: Vec<Row> = document["runs"][0]["results"]
        .as_array()
        .expect("array")
        .iter()
        .map(|result| {
            let rule = text(&result["ruleId"]);
            let place = &result["locations"][0]["physicalLocation"];
            (
                rule.clone(),
                text(&result["properties"]["severity"]),
                languages.get(&rule).cloned().unwrap_or_default(),
                text(&place["artifactLocation"]["uri"]),
                place["region"]["startLine"].to_string(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn counts(rows: &[Row], pick: impl Fn(&Row) -> &String) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for row in rows {
        *counts.entry(pick(row).clone()).or_insert(0) += 1;
    }
    counts
}

fn check(case: &str) {
    let (out, output) = scan_to_dir(&tree(case), ALL_FORMATS, &[]);
    assert!(matches!(output.status.code(), Some(0 | 1)), "{case}");
    let findings = json(&out, "torvon.findings.json");
    let from_json = findings_json_rows(&findings);
    let languages: BTreeMap<String, String> = from_json
        .iter()
        .map(|row| (row.0.clone(), row.2.clone()))
        .collect();
    let from_cbom = cbom_rows(&json(&out, "torvon.cbom.json"));
    let from_sarif = sarif_rows(&json(&out, "torvon.sarif"), &languages);
    assert!(!from_json.is_empty(), "{case} has findings to compare");
    assert_eq!(from_cbom, from_json, "{case}: CBOM and findings JSON");
    let alerting: Vec<Row> = from_json
        .iter()
        .filter(|row| row.1 != "informational")
        .cloned()
        .collect();
    assert_eq!(from_sarif, alerting, "{case}: SARIF and findings JSON");

    let summary = &findings["summary"];
    assert_eq!(summary["findings"], from_json.len(), "{case}");
    for (severity, count) in counts(&from_json, |row| &row.1) {
        assert_eq!(
            summary["by_severity"][&severity], count,
            "{case} {severity}"
        );
    }
    for (language, count) in counts(&from_json, |row| &row.2) {
        let total: u64 = summary["by_language"][&language]
            .as_object()
            .expect("object")
            .values()
            .filter_map(Value::as_u64)
            .sum();
        assert_eq!(total, count as u64, "{case} {language}");
    }
    check_pqc(case, &out, &findings);
    let page = written(&out, "torvon-report.html");
    for row in &from_json {
        assert!(page.contains(&row.0), "{case}: HTML lacks {}", row.0);
    }
}

/// The vulnerable count is the same in the CBOM, the findings JSON and SARIF.
fn check_pqc(case: &str, out: &TempDir, findings: &Value) {
    let cbom = written(out, "torvon.cbom.json");
    let sarif = json(out, "torvon.sarif");
    let vulnerable = &findings["summary"]["pqc"]["vulnerable"];
    let total: u64 = ["key_exchange", "signature", "undetermined"]
        .iter()
        .filter_map(|name| vulnerable[*name].as_u64())
        .sum();
    assert!(total > 0, "{case} has a vulnerable finding to compare");
    let in_cbom = cbom.matches(":pqc\",\"value\":\"vulnerable\"").count();
    let in_sarif = sarif["runs"][0]["results"]
        .as_array()
        .expect("array")
        .iter()
        .filter(|result| result["properties"]["pqc"] == "vulnerable")
        .count();
    assert_eq!(in_cbom as u64, total, "{case}: CBOM");
    assert_eq!(in_sarif as u64, total, "{case}: SARIF");
}

#[test]
fn java_mixed_agrees_across_the_four_outputs() {
    check("java-mixed");
}

#[test]
fn ts_mixed_agrees_across_the_four_outputs() {
    check("ts-mixed");
}

#[test]
fn a_tree_of_three_languages_agrees_across_the_four_outputs() {
    check("mixed-java-ts-csharp");
}

/// Rule, file, line, name, primitive and key size of one finding.
type Named = (String, String, String, String, String, String);

fn cbom_named(document: &Value) -> Vec<Named> {
    let mut rows = Vec::new();
    for component in document["components"].as_array().expect("array") {
        let properties: BTreeMap<String, String> = component["properties"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| (text(&p["name"]), text(&p["value"])))
            .collect();
        let primitive = component
            .pointer("/cryptoProperties/algorithmProperties/primitive")
            .map_or_else(|| "unknown".to_string(), text);
        let size = properties
            .get("torvon:key-size")
            .cloned()
            .unwrap_or_default();
        for (key, rule) in &properties {
            let Some(finding) = key.strip_suffix(":rule-id") else {
                continue;
            };
            let field = |name: &str| {
                properties
                    .get(&format!("{finding}:{name}"))
                    .cloned()
                    .unwrap_or_default()
            };
            rows.push((
                rule.clone(),
                field("file"),
                field("line"),
                text(&component["name"]),
                primitive.clone(),
                size.clone(),
            ));
        }
    }
    rows.sort();
    rows
}

#[test]
fn the_four_outputs_agree_on_name_primitive_and_size() {
    let (out, _) = scan_to_dir(&tree("cbom-assets"), ALL_FORMATS, &["--sarif-inventory"]);
    let findings = json(&out, "torvon.findings.json");
    let size = |value: &Value| value.as_u64().map(|n| n.to_string()).unwrap_or_default();
    let mut listed: Vec<Named> = findings["findings"]
        .as_array()
        .expect("array")
        .iter()
        .map(|f| {
            (
                text(&f["rule"]),
                text(&f["file"]),
                f["line"].to_string(),
                text(&f["algorithm"]),
                text(&f["primitive"]),
                size(&f["key_size"]),
            )
        })
        .collect();
    listed.sort();
    assert_eq!(cbom_named(&json(&out, "torvon.cbom.json")), listed);
    let sarif = written(&out, "torvon.sarif");
    let html = written(&out, "torvon-report.html");
    for (_, _, _, name, _, _) in &listed {
        assert!(sarif.contains(&format!("\"{name}: ")), "SARIF: {name}");
        assert!(html.contains(name.as_str()), "HTML: {name}");
    }
}
