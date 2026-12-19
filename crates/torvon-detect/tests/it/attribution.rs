//! Material taken from the sonar-cryptography catalogue (Apache License 2.0) keeps its notice:
//! a rule whose references name that catalogue must be listed in `corpus/ATTRIBUTION.md`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;

use torvon_rules::{builtin_rules, RuleSet};

const CATALOGUE: &str = "sonar-cryptography";

#[test]
fn a_rule_that_names_the_catalogue_is_listed_in_the_attribution_file() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/ATTRIBUTION.md");
    let attribution = fs::read_to_string(file).expect("the attribution file exists");
    let set = builtin_rules().expect("the catalogue loads");
    let mut unlisted = Vec::new();
    for rule in set.rules() {
        let names_it = rule
            .references
            .iter()
            .any(|reference| reference.to_lowercase().contains(CATALOGUE));
        if names_it && !attribution.contains(rule.id.as_str()) {
            unlisted.push(rule.id.clone());
        }
    }
    assert!(unlisted.is_empty(), "not in ATTRIBUTION.md: {unlisted:?}");
}

#[test]
fn the_attribution_file_holds_the_license_name_and_the_catalogue() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/ATTRIBUTION.md");
    let attribution = fs::read_to_string(file).expect("the attribution file exists");
    assert!(attribution.contains("Apache License"));
    assert!(attribution.contains(CATALOGUE));
}
