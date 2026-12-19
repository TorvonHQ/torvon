//! Every golden `.sarif` file is valid against the official SARIF 2.1.0 schema.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;

const SCHEMA: &str = include_str!("../../schemas/sarif-2.1.0.schema.json");

#[test]
fn every_golden_sarif_validates_against_the_official_schema() {
    let schema = serde_json::from_str(SCHEMA).expect("schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("schema compiles");
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/golden");
    let mut checked = 0;
    for entry in fs::read_dir(golden).expect("golden folder") {
        let path = entry.expect("entry").path();
        if path
            .extension()
            .is_none_or(|extension| extension != "sarif")
        {
            continue;
        }
        let text = fs::read_to_string(&path).expect("golden file");
        let document = serde_json::from_str(&text).expect("JSON");
        let errors: Vec<String> = validator
            .iter_errors(&document)
            .map(|error| error.to_string())
            .collect();
        assert_eq!(errors, Vec::<String>::new(), "{}", path.display());
        checked += 1;
    }
    assert!(checked > 0);
}
