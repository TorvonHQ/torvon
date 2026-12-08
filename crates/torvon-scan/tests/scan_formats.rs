//! The report formats: where json, html and sarif go, which are
//! refused, and what a failed write says.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod report_support;
mod torvon_command;

use std::fs;

use report_support::{listing, scan, scan_to_dir, text, tree, written, ALL_FILES, ALL_FORMATS};
use serde_json::Value;
use tempfile::TempDir;
use torvon_cbom::{validate_cbom, Verdict};

fn stdout_of(format: &str) -> String {
    let path = tree("java-mixed");
    let output = scan(&[text(&path), "--format", format]);
    assert_eq!(output.status.code(), Some(0), "{format}");
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

#[test]
fn cbom_alone_still_goes_to_stdout_and_validates() {
    let path = tree("java-mixed");
    let output = scan(&[text(&path), "--format", "cbom"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(validate_cbom(&output.stdout), Verdict::Valid);
}

#[test]
fn json_alone_goes_to_stdout_as_the_findings_document() {
    let document: Value = serde_json::from_str(&stdout_of("json")).expect("JSON");
    assert_eq!(document["schema"], 1);
    assert_eq!(document["summary"]["findings"], 6);
}

#[test]
fn html_alone_goes_to_stdout_as_one_page() {
    let page = stdout_of("html");
    assert!(page.starts_with("<!doctype html>"), "{}", &page[..40]);
    assert!(page.trim_end().ends_with("</html>"));
}

#[test]
fn sarif_alone_goes_to_stdout_with_the_tool_version_of_this_build() {
    let document: Value = serde_json::from_str(&stdout_of("sarif")).expect("JSON");
    assert_eq!(document["version"], "2.1.0");
    let driver = &document["runs"][0]["tool"]["driver"];
    assert_eq!(driver["name"], "torvon");
    assert_eq!(driver["version"], env!("CARGO_PKG_VERSION"));
}

fn sarif_results(extra: &[&str]) -> Vec<Value> {
    let path = tree("java-mixed");
    let mut args = vec![text(&path), "--format", "sarif"];
    args.extend_from_slice(extra);
    let output = scan(&args);
    assert_eq!(output.status.code(), Some(0));
    let document: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    document["runs"][0]["results"]
        .as_array()
        .expect("array")
        .clone()
}

#[test]
fn sarif_lists_the_inventory_only_when_asked() {
    let alerts = sarif_results(&[]);
    assert!(alerts
        .iter()
        .all(|result| result["properties"]["severity"] != "informational"));
    let all = sarif_results(&["--sarif-inventory"]);
    assert_eq!(all.len(), 6);
    assert!(alerts.len() < all.len());
}

#[test]
fn the_sarif_inventory_flag_changes_no_other_format() {
    let path = tree("java-mixed");
    let (plain, _) = scan_to_dir(&path, "json", &[]);
    let (asked, output) = scan_to_dir(&path, "json", &["--sarif-inventory"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        written(&plain, "torvon.findings.json"),
        written(&asked, "torvon.findings.json")
    );
}

#[test]
fn two_formats_write_exactly_two_files_and_stdout_stays_empty() {
    let path = tree("java-mixed");
    let (out, output) = scan_to_dir(&path, "cbom,html", &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert_eq!(
        listing(&out.path().join("report")),
        ["torvon-report.html", "torvon.cbom.json"]
    );
}

#[test]
fn all_formats_write_the_four_fixed_names() {
    let path = tree("java-mixed");
    let (out, output) = scan_to_dir(&path, ALL_FORMATS, &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    let mut expected = ALL_FILES.to_vec();
    expected.sort_unstable();
    assert_eq!(listing(&out.path().join("report")), expected);
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.starts_with("scanned 4 files"), "{stderr}");
}

#[test]
fn a_repeated_format_is_written_once() {
    let path = tree("java-mixed");
    let (out, output) = scan_to_dir(&path, "sarif,sarif", &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(listing(&out.path().join("report")), ["torvon.sarif"]);
}

#[test]
fn text_is_still_refused_with_no_output() {
    let path = tree("java-mixed");
    let output = scan(&[text(&path), "--format", "text"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(
        stderr.contains("--format text: arrives in a later release"),
        "{stderr}"
    );
    assert!(
        stderr.contains("sarif"),
        "the hint names the delivered formats: {stderr}"
    );
}

#[test]
fn text_among_other_formats_is_refused_before_anything_is_created() {
    let path = tree("java-mixed");
    let work = TempDir::new().expect("temp dir");
    let target = work.path().join("report");
    let output = scan(&[text(&path), "--format", "json,text", "--out", text(&target)]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(!target.exists(), "nothing is created in --out");
}

#[test]
fn only_the_requested_files_are_replaced_and_other_files_are_left_alone() {
    let path = tree("java-mixed");
    let work = TempDir::new().expect("temp dir");
    let target = work.path().join("report");
    fs::create_dir_all(&target).expect("make dir");
    fs::write(target.join("torvon.sarif"), "old sarif").expect("write");
    fs::write(target.join("torvon.cbom.json"), "old cbom").expect("write");
    fs::write(target.join("notes.txt"), "keep").expect("write");
    let output = scan(&[text(&path), "--format", "cbom", "--out", text(&target)]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(target.join("torvon.sarif")).expect("read"),
        "old sarif"
    );
    assert_eq!(
        fs::read_to_string(target.join("notes.txt")).expect("read"),
        "keep"
    );
    let cbom = fs::read(target.join("torvon.cbom.json")).expect("read");
    assert_eq!(validate_cbom(&cbom), Verdict::Valid);
}

#[test]
fn a_file_that_cannot_be_replaced_exits_2_and_names_written_and_unwritten_files() {
    let path = tree("java-mixed");
    let work = TempDir::new().expect("temp dir");
    let target = work.path().join("report");
    fs::create_dir_all(target.join("torvon.sarif")).expect("a directory under the name");
    let output = scan(&[
        text(&path),
        "--format",
        "cbom,sarif",
        "--out",
        text(&target),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("written: none"), "{stderr}");
    assert!(
        stderr.contains("not written: torvon.cbom.json, torvon.sarif"),
        "{stderr}"
    );
    assert!(
        target.join("torvon.sarif").is_dir(),
        "the directory is left alone"
    );
    assert!(!target.join("torvon.cbom.json").exists());
}

#[test]
fn the_written_findings_document_and_sarif_agree_with_the_stderr_summary() {
    let path = tree("java-mixed");
    let (out, output) = scan_to_dir(&path, ALL_FORMATS, &[]);
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(
        stderr.contains("6 findings: 2 critical, 3 high, 0 medium, 0 low, 1 info"),
        "{stderr}"
    );
    let findings: Value =
        serde_json::from_str(&written(&out, "torvon.findings.json")).expect("JSON");
    let counts = &findings["summary"]["by_severity"];
    assert_eq!(counts["critical"], 2);
    assert_eq!(counts["high"], 3);
    assert_eq!(counts["informational"], 1);
    let sarif: Value = serde_json::from_str(&written(&out, "torvon.sarif")).expect("JSON");
    let levels: Vec<&str> = sarif["runs"][0]["results"]
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|result| result["level"].as_str())
        .collect();
    assert_eq!(levels.iter().filter(|level| **level == "error").count(), 5);
    // The one informational finding is inventory, which the SARIF leaves out by default.
    assert_eq!(levels.len(), 5);
    let cbom = written(&out, "torvon.cbom.json");
    let page = written(&out, "torvon-report.html");
    for finding in findings["findings"].as_array().expect("array") {
        let rule = finding["rule"].as_str().expect("rule id");
        assert!(cbom.contains(rule), "CBOM lacks {rule}");
        assert!(page.contains(rule), "HTML lacks {rule}");
    }
}
