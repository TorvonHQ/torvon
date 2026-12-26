//! The CBOM of each corpus tree equals its golden file, byte for byte.
//!
//! To rewrite a golden file after a deliberate change, run with `TORVON_BLESS=1` and review
//! the new file before committing it.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;

use support::{corpus, scan, stamp, tree};
use torvon_cbom::to_cbom_json;

fn check(name: &str) {
    let outcome = scan(&tree(name));
    let actual = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    let golden = corpus().join("golden").join(format!("{name}.cbom.json"));
    if std::env::var("TORVON_BLESS").as_deref() == Ok("1") {
        fs::create_dir_all(golden.parent().expect("a file has a parent")).expect("make dir");
        fs::write(&golden, &actual).expect("write golden");
    }
    let expected = fs::read_to_string(&golden).expect("the golden file exists");
    assert_eq!(actual, expected, "{name}: the CBOM changed");
}

#[test]
fn the_mixed_java_tree_matches_its_golden_file() {
    check("java-mixed");
}

#[test]
fn the_clean_tree_matches_its_golden_file() {
    check("clean");
}

#[test]
fn the_mixed_typescript_tree_matches_its_golden_file() {
    check("ts-mixed");
}

#[test]
fn the_clean_typescript_tree_matches_its_golden_file() {
    check("ts-clean");
}

#[test]
fn the_typescript_coverage_tree_matches_its_golden_file() {
    check("ts-coverage");
}

#[test]
fn the_mixed_csharp_tree_matches_its_golden_file() {
    check("dotnet-mixed");
}

#[test]
fn the_clean_csharp_tree_matches_its_golden_file() {
    check("dotnet-clean");
}

#[test]
fn the_csharp_coverage_tree_matches_its_golden_file() {
    check("dotnet-coverage");
}

#[test]
fn the_mixed_java_typescript_and_csharp_tree_matches_its_golden_file() {
    check("mixed-java-ts-csharp");
}

#[test]
fn the_mixed_terraform_tree_matches_its_golden_file() {
    check("terraform-mixed");
}

#[test]
fn the_configuration_tree_matches_its_golden_file() {
    check("dotnet-config");
}

#[test]
fn the_same_legacy_protocol_in_configuration_and_in_code_gives_two_findings() {
    let outcome = scan(&tree("dotnet-config"));
    let files: Vec<&str> = outcome
        .content
        .findings
        .iter()
        .filter(|f| f.rule_id == "legacy-tls-config-csharp" || f.rule_id.contains("protocol"))
        .map(|f| f.place.path())
        .collect();
    assert!(files.contains(&"appsettings.Production.json"), "{files:?}");
    assert!(files.contains(&"src/Program.cs"), "{files:?}");
}

#[test]
fn the_mixed_javascript_tree_matches_its_golden_file() {
    check("js-mixed");
}

#[test]
fn the_mixed_java_typescript_and_javascript_tree_matches_its_golden_file() {
    check("mixed-java-ts-js");
}

#[test]
fn the_dotnet_libraries_tree_matches_its_golden_file() {
    check("dotnet-libraries");
}

#[test]
fn the_cbom_assets_tree_matches_its_golden_file() {
    check("cbom-assets");
}

#[test]
fn the_hybrid_kem_tree_matches_its_golden_file() {
    check("hybrid-kem");
}
