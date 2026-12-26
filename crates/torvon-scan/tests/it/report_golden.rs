//! The report files of the corpus trees, byte for byte.
//!
//! `TORVON_BLESS=1 cargo test -p torvon-scan --test it report_golden::` rewrites the golden files;
//! review each one by hand before committing it.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_support;

use std::fs;
use std::path::{Path, PathBuf};

use report_support::{scan_to_dir, tree, without_revision, written, ALL_FORMATS};

/// Written file name, golden extension.
const FILES: [(&str, &str); 3] = [
    ("torvon.findings.json", "findings.json"),
    ("torvon-report.html", "html"),
    ("torvon.sarif", "sarif"),
];

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/golden")
}

fn check(case: &str, extra: &[&str]) {
    let (out, output) = scan_to_dir(&tree(case), ALL_FORMATS, extra);
    assert!(
        matches!(output.status.code(), Some(0 | 1)),
        "{case}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for (name, extension) in FILES {
        let produced = without_revision(&written(&out, name));
        let golden = golden_dir().join(format!("{case}.{extension}"));
        if std::env::var_os("TORVON_BLESS").is_some() {
            fs::write(&golden, &produced).expect("write golden");
        }
        let expected = fs::read_to_string(&golden)
            .map_err(|_| format!("missing golden {}", golden.display()))
            .expect("golden file exists")
            .replace("\r\n", "\n");
        assert_eq!(produced, expected, "{case}.{extension}");
    }
}

#[test]
fn java_mixed() {
    check("java-mixed", &[]);
}

#[test]
fn clean() {
    check("clean", &[]);
}

#[test]
fn terraform_mixed() {
    check("terraform-mixed", &[]);
}

#[test]
fn ts_mixed() {
    check("ts-mixed", &[]);
}

#[test]
fn ts_coverage() {
    check("ts-coverage", &[]);
}

#[test]
fn dotnet_mixed() {
    check("dotnet-mixed", &[]);
}

#[test]
fn dotnet_libraries() {
    check("dotnet-libraries", &[]);
}

#[test]
fn mixed_java_ts_csharp() {
    check("mixed-java-ts-csharp", &[]);
}

#[test]
fn report_coverage_shows_a_too_large_file_a_non_source_file_and_a_language_without_rules() {
    check("report-coverage", &["--max-file-size", "200B"]);
}

#[test]
fn the_report_coverage_tree_is_partial_in_sarif() {
    let path = tree("report-coverage");
    let (out, _) = scan_to_dir(&path, "sarif", &["--max-file-size", "200B"]);
    let sarif = written(&out, "torvon.sarif");
    assert!(sarif.contains("\"executionSuccessful\": false"), "{sarif}");
}

#[test]
fn cbom_assets() {
    check("cbom-assets", &[]);
}

#[test]
fn hybrid_kem_inventory() {
    check("hybrid-kem", &["--sarif-inventory"]);
}
